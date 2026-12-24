//! `d_basesNP` functions reached only through tables, translated from the listings by
//! script (straight-line code and forward branches). Regenerate instead of editing.

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{call1, call2, call3, call4, call5, call6, fadds, fsubs, read_f32, read_u16, read_u32, read_u8, write_f32, write_u16, write_u32, write_u8};
use crate::runtime::cpp::{ptmf_scall_target, Descriptor};
use super::fctiwz;

/// Runs 17 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806D2CA0` (`d_basesNP`), 556 bytes.
pub unsafe fn step_through_80064f50_806d2ca0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8006_4F50, this as u32, 0);
    if result == 0 {
        call1(platform::rel(0x806D_3540usize), this as u32);
        let object_394 = read_u32(this + 0x394) as usize;
        let method_4 = read_u32(object_394 + 0x10) as usize;
        call1(method_4, (this + 0x394) as u32);
        let field_e8 = read_f32(this + 0xE8);
        let method_call = platform::guest_fn!(0x800C_1510, fn(u32, f32) -> u32);
        method_call((this + 0x65C) as u32, field_e8);
        call1(0x800C_1230, (this + 0x65C) as u32);
        call2(0x800C_12B0, (stack + 8) as u32, (this + 0x65C) as u32);
        let global = read_f32(platform::rel(0x807C_B5D4usize));
        let local_14 = read_f32(stack + 0xC);
        write_f32(this + 0xB0, fadds(f64::from(global), f64::from(local_14)));
        let local_10 = read_f32(stack + 8);
        let method_call = platform::guest_fn!(platform::rel(0x806D_3890usize), fn(u32, f32) -> u32);
        let result_7 = method_call(this as u32, local_10);
        if result_7 != 0 {
            write_u8(this + 0x772, 1);
        }
        let field_772 = u32::from(read_u8(this + 0x772));
        if field_772 != 0 {
            let local_10_2 = read_f32(stack + 8);
            let pointer = read_u32(0x8042_9E00) as usize;
            let field_38 = read_f32(pointer + 0x38);
            let field_40 = read_f32(pointer + 0x40);
            let chosen: u32;
            if field_38 >= local_10_2 {
                write_f32(this + 0xAC, field_38);
                let global_2 = read_f32(platform::rel(0x807C_B5C0usize));
                let method_call = platform::guest_fn!(0x800C_12F0, fn(u32, f32, f32) -> f32);
                let result_8 = method_call((this + 0x65C) as u32, field_38, global_2);
                let global_3 = read_f32(platform::rel(0x807C_B5D4usize));
                write_f32(this + 0xB0, fadds(f64::from(global_3), f64::from(result_8)));
                chosen = 1;
            } else {
                let chosen_2: u32;
                if fadds(f64::from(field_38), f64::from(field_40)) <= local_10_2 {
                    write_f32(this + 0xAC, fadds(f64::from(field_38), f64::from(field_40)));
                    write_f32(stack + 8, fadds(f64::from(field_38), f64::from(field_40)));
                    let method_call = platform::guest_fn!(0x800C_12D0, fn(u32, u32, f32, f32) -> u32);
                    method_call((this + 0x65C) as u32, (stack + 8) as u32, field_38, fadds(f64::from(field_38), f64::from(field_40)));
                    chosen_2 = 1;
                } else {
                    write_f32(this + 0xAC, local_10_2);
                    chosen_2 = 0;
                }
                chosen = chosen_2;
            }
            let object_6c8 = read_u32(this + 0x6C8) as usize;
            let method_2 = read_u32(object_6c8 + 0x28) as usize;
            let result_10 = call1(method_2, (this + 0x6C8) as u32);
            let vtable = read_u32(result_10 as usize) as usize;
            let method = read_u32(vtable + 0x10) as usize;
            let result_11 = call2(method, result_10, 0x8035_8E50);
            if result_11 == 0 {
                let global_4 = read_f32(platform::rel(0x807C_B5E0usize));
                let field_e8_2 = read_f32(this + 0xE8);
                write_u32(stack + 0x14, fctiwz((f64::from(global_4) * f64::from(field_e8_2)) as f32));
                let local_1c = read_u32(stack + 0x14);
                if (local_1c as i16 as u32) != 0 {
                    if chosen == 0 {
                        let field_ac = read_f32(this + 0xAC);
                        let field_b8 = read_f32(this + 0xB8);
                        if !(field_ac == field_b8) {
                            write_u32(stack + 0x14, fctiwz((f64::from(global_4) * f64::from(field_e8_2)) as f32));
                            let field_0 = read_u32(this);
                            let local_1c_2 = read_u32(stack + 0x14);
                            let global_5 = read_u32(0x8042_9D60);
                            let method_call = platform::guest_fn!(0x8006_A4B0, fn(u32, u32, f32) -> u32);
                            method_call(stack as u32, (this + 0xAC) as u32, field_ac);
                            call6(0x8019_95A0, global_5, 0x2AE, field_0, stack as u32, local_1c_2 as i16 as u32, 0);
                            call1(platform::rel(0x806D_3510usize), this as u32);
                        }
                    }
                }
            }
        }
        let field_104 = read_u16(this + 0x104) as i16 as u32;
        write_u16(this + 0x410, field_104 as u16);
        let object_3d0 = read_u32(this + 0x3D0) as usize;
        let method_3 = read_u32(object_3d0 + 0xC) as usize;
        call1(method_3, (this + 0x3D0) as u32);
        call1(platform::rel(0x806D_3370usize), this as u32);
        call1(platform::rel(0x806D_2F80usize), this as u32);
    }
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806D2ED0` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_virtual_806d2ed0(this: usize) -> u32 {
    let field_76b = u32::from(read_u8(this + 0x76B));
    if field_76b != 0 {
        let field_768 = read_u16(this + 0x768) as i16 as u32;
        if (field_768 as i32) >= (0x80u32 as i32) {
            let object_480 = read_u32(this + 0x480) as usize;
            let method_2 = read_u32(object_480 + 0x14) as usize;
            call1(method_2, (this + 0x480) as u32);
            return 1;
        }
        if (field_768 >> 2) & 1 == 0 {
            let object_480_2 = read_u32(this + 0x480) as usize;
            let method = read_u32(object_480_2 + 0x14) as usize;
            call1(method, (this + 0x480) as u32);
            return 1;
        }
    } else {
        let object_480_3 = read_u32(this + 0x480) as usize;
        let method_3 = read_u32(object_480_3 + 0x14) as usize;
        call1(method_3, (this + 0x480) as u32);
    }
    1
}

/// Calls `0x800DAED0`.
///
/// # Original (untabled)
/// - Address: `0x806D2F30` (`d_basesNP`), 68 bytes.
pub unsafe fn call_800daed0_806d2f30(this: usize) -> u32 {
    let field_748 = read_u32(this + 0x748);
    let chosen: u32;
    if field_748 != 0 {
        write_u8(this + 0x76E, 1);
        chosen = 0;
    } else {
        call1(0x800D_AED0, (this + 0x3D0) as u32);
        chosen = 1;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806D3B40` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806d3b40() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806D3B50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806d3b50() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806D3C00` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806d3c00() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806D3C10` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806d3c10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806D3F30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806d3f30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806D3F40` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806d3f40() {
}

/// Calls `0x806D3840`.
///
/// # Original (untabled)
/// - Address: `0x806D3F50` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_806d3840_806d3f50(arg3: u32) -> u32 {
    let result = call2(platform::rel(0x806D_3840usize), arg3, 0);
    result
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806D3F60` (`d_basesNP`), 332 bytes.
pub unsafe fn step_through_8015f9f0_806d3f60(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x65C) as u32) != 0 {
            if ((this + 0x6C8) as u32) != 0 {
                if ((this + 0x6C8) as u32) != 0 {
                    if ((this + 0x708) as u32) != 0 {
                        if ((this + 0x708) as u32) != 0 {
                            if ((this + 0x720) as u32) != 0 {
                                call2(0x8015_F9F0, (this + 0x720) as u32, 0);
                            }
                        }
                    }
                    if ((this + 0x6CC) as u32) != 0 {
                        if ((this + 0x6CC) as u32) != 0 {
                            if ((this + 0x6E4) as u32) != 0 {
                                call2(0x8015_F9F0, (this + 0x6E4) as u32, 0);
                            }
                        }
                    }
                }
            }
            call4(0x802D_CA98, (this + 0x65C) as u32, platform::rel(0x8060_1D10u32), 8, 7);
        }
        if ((this + 0x528) as u32) != 0 {
            write_u32(this + 0x528, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x528) as u32, 0x8032_9958);
            if ((this + 0x528) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x528) as u32, 0);
            }
        }
        call2(0x8016_6A70, (this + 0x4FC) as u32, 0xFFFF_FFFF);
        if ((this + 0x4C0) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x4C0) as u32, 0);
        }
        call2(0x8016_9D20, (this + 0x480) as u32, 0xFFFF_FFFF);
        call2(0x8006_9060, (this + 0x460) as u32, 0xFFFF_FFFF);
        if (this as u32) != 0 {
            if ((this + 0x3D0) as u32) != 0 {
                call2(0x800D_AE00, (this + 0x3D0) as u32, 0);
            }
            call2(0x8006_71B0, this as u32, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806D40B0` (`d_basesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_806d40b0() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_AD68usize));
    let global_2 = read_u32(platform::rel(0x807F_AD6Cusize));
    let global_3 = read_u32(platform::rel(0x807F_AD70usize));
    let global_4 = read_u32(platform::rel(0x807F_AD74usize));
    let global_5 = read_u32(platform::rel(0x807F_AD78usize));
    let global_6 = read_u32(platform::rel(0x807F_AD7Cusize));
    let global_7 = read_u32(platform::rel(0x807F_AD80usize));
    let global_8 = read_u32(platform::rel(0x807F_AD84usize));
    let global_9 = read_u32(platform::rel(0x807F_AD88usize));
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
    method_call(platform::rel(0x8082_D5D0u32), platform::rel(0x807F_ADD4u32), platform::rel(0x807F_AD80u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_D5D0usize), platform::rel(0x807F_AE40u32));
    write_u32(platform::rel(0x8082_D5DCusize), local_68);
    write_u32(platform::rel(0x8082_D5E0usize), local_6c);
    write_u32(platform::rel(0x8082_D5E4usize), local_70);
    write_u32(platform::rel(0x8082_D5E8usize), local_5c);
    write_u32(platform::rel(0x8082_D5ECusize), local_60);
    write_u32(platform::rel(0x8082_D5F0usize), local_64);
    write_u32(platform::rel(0x8082_D5F4usize), local_50);
    write_u32(platform::rel(0x8082_D5F8usize), local_54);
    write_u32(platform::rel(0x8082_D5FCusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_D5D0u32), platform::rel(0x806D_4330u32), platform::rel(0x8082_D5C0u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x807F_AD8Cusize));
    let global_11 = read_u32(platform::rel(0x807F_AD90usize));
    let global_12 = read_u32(platform::rel(0x807F_AD94usize));
    let global_13 = read_u32(platform::rel(0x807F_AD98usize));
    let global_14 = read_u32(platform::rel(0x807F_AD9Cusize));
    let global_15 = read_u32(platform::rel(0x807F_ADA0usize));
    let global_16 = read_u32(platform::rel(0x807F_ADA4usize));
    let global_17 = read_u32(platform::rel(0x807F_ADA8usize));
    let global_18 = read_u32(platform::rel(0x807F_ADACusize));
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
    method_call(platform::rel(0x8082_D610u32), platform::rel(0x807F_ADF8u32), platform::rel(0x807F_ADA4u32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_D610usize), platform::rel(0x807F_AE40u32));
    write_u32(platform::rel(0x8082_D61Cusize), local_44);
    write_u32(platform::rel(0x8082_D620usize), local_48);
    write_u32(platform::rel(0x8082_D624usize), local_4c);
    write_u32(platform::rel(0x8082_D628usize), local_38);
    write_u32(platform::rel(0x8082_D62Cusize), local_3c);
    write_u32(platform::rel(0x8082_D630usize), local_40);
    write_u32(platform::rel(0x8082_D634usize), local_2c);
    write_u32(platform::rel(0x8082_D638usize), local_30);
    write_u32(platform::rel(0x8082_D63Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_D610u32), platform::rel(0x806D_4330u32), platform::rel(0x8082_D600u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x807F_ADB0usize));
    let global_20 = read_u32(platform::rel(0x807F_ADB4usize));
    let global_21 = read_u32(platform::rel(0x807F_ADB8usize));
    let global_22 = read_u32(platform::rel(0x807F_ADBCusize));
    let global_23 = read_u32(platform::rel(0x807F_ADC0usize));
    let global_24 = read_u32(platform::rel(0x807F_ADC4usize));
    let global_25 = read_u32(platform::rel(0x807F_ADC8usize));
    let global_26 = read_u32(platform::rel(0x807F_ADCCusize));
    let global_27 = read_u32(platform::rel(0x807F_ADD0usize));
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
    method_call(platform::rel(0x8082_D650u32), platform::rel(0x807F_AE1Cu32), platform::rel(0x807F_ADC8u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_D650usize), platform::rel(0x807F_AE40u32));
    write_u32(platform::rel(0x8082_D65Cusize), local_20);
    write_u32(platform::rel(0x8082_D660usize), local_24);
    write_u32(platform::rel(0x8082_D664usize), local_28);
    write_u32(platform::rel(0x8082_D668usize), local_14);
    write_u32(platform::rel(0x8082_D66Cusize), local_18);
    write_u32(platform::rel(0x8082_D670usize), local_1c);
    write_u32(platform::rel(0x8082_D674usize), global_19);
    write_u32(platform::rel(0x8082_D678usize), local_c);
    write_u32(platform::rel(0x8082_D67Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8082_D650u32), platform::rel(0x806D_4330u32), platform::rel(0x8082_D640u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806D4390` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806d4390(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806D4420` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806d4420(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806D4550` (`d_basesNP`), 796 bytes.
pub unsafe fn step_through_800437d0_806d4550(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    write_u32(stack + 0x10, 0x4330_0000);
    write_u32(stack + 0x18, 0x4330_0000);
    call2(0x8004_37D0, (this + 0xDC) as u32, (this + 0xB4) as u32);
    let field_4 = read_u32(this + 4);
    let chosen: u32;
    if (((field_4 & 0xF).wrapping_add(1)) as i32) < (2u32 as i32) {
        chosen = 2;
    } else {
        chosen = (field_4 & 0xF).wrapping_add(1);
    }
    let global = read_f32(platform::rel(0x807C_B644usize));
    write_u32(stack + 0x14, (chosen << 4) ^ 0x8000_0000);
    let field_4_2 = read_u32(this + 4);
    write_u32(stack + 0x1C, chosen ^ 0x8000_0000);
    let global_2 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_B658usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_B658usize) + 4)));
    let local_18 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    let local_20 = f64::from_bits((u64::from(read_u32(stack + 0x18)) << 32) | u64::from(read_u32(stack + 0x18 + 4)));
    let global_3 = read_f32(platform::rel(0x807C_B640usize));
    write_f32(stack, global);
    write_f32(this + 0x5AC, fsubs(local_18, global_2));
    write_f32(this + 0x5B0, (f64::from(global_3) * f64::from(fsubs(local_18, global_2))) as f32);
    write_f32(this + 0xDC, (f64::from(global_3) * f64::from(fsubs(local_20, global_2))) as f32);
    write_f32(stack + 4, global);
    write_f32(stack + 8, global);
    let chosen_2: u32;
    if (field_4_2 >> 20) & 0xF == 1 {
        chosen_2 = 1;
    } else {
        let chosen_3: u32;
        if (field_4_2 >> 20) & 0xF == 2 {
            chosen_3 = 4;
        } else {
            chosen_3 = 0;
        }
        chosen_2 = chosen_3;
    }
    let local_8 = read_f32(stack);
    let local_c = read_f32(stack + 4);
    let local_10 = read_f32(stack + 8);
    write_u32(this + 0x500, chosen);
    write_f32(this + 0x4CC, local_8);
    write_f32(this + 0x4D0, local_c);
    write_f32(this + 0x4D4, local_10);
    write_u32(this + 0x504, chosen_2);
    write_u16(this + 0x4F0, 0);
    write_u16(this + 0x4F2, 0);
    write_u16(this + 0x4F4, 0);
    let method_call = platform::guest_fn!(0x800C_06C0, fn(u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x3D4) as u32, chosen, chosen_2, local_c, local_8, global_3, fsubs(local_18, global_2), global_2 as f32);
    call1(0x800B_FE70, (this + 0x57C) as u32);
    let global_4 = read_f32(platform::rel(0x807C_B644usize));
    let field_5b0 = read_f32(this + 0x5B0);
    let global_5 = read_f32(platform::rel(0x807C_B648usize));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x58C, field_b0);
    let global_6 = read_f32(0x8042_B7A8);
    write_f32(this + 0x588, field_ac);
    write_f32(this + 0x590, field_b4);
    write_f32(this + 0x5A0, global_4);
    write_f32(this + 0xD0, fadds(f64::from(field_5b0), f64::from(global_4)));
    write_f32(this + 0xD4, global_4);
    write_f32(this + 0xD8, global_4);
    let global_7 = u32::from(read_u8(0x8042_9D28));
    write_u8(this + 0x552, global_7 as u8);
    let method_call = platform::guest_fn!(0x800D_B180, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x508) as u32, this as u32, 0, 1, 0, fadds(f64::from(field_5b0), f64::from(global_4)), global_4, global_6, fadds(f64::from(global_5), f64::from(field_5b0)), -(fadds(f64::from(global_5), f64::from(field_5b0))), field_ac);
    call1(0x800D_AE80, (this + 0x508) as u32);
    let field_4_3 = read_u32(this + 4);
    write_u8(this + 0x5C0, ((field_4_3 >> 16) & 1) as u8);
    write_u8(this + 0x348, ((field_4_3 >> 16) & 1) as u8);
    if (field_4_3 >> 16) & 1 == 1 {
        let global_8 = read_f32(platform::rel(0x807C_B644usize));
        let global_9 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_B658usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_B658usize) + 4)));
        write_u32(stack + 0x14, (0u32.wrapping_sub(((field_4_3 >> 8) & 0xF) << 4)) ^ 0x8000_0000);
        let local_18_2 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
        write_f32(this + 0x5A8, global_8);
        write_f32(this + 0x5A4, fsubs(local_18_2, global_9));
    } else {
        let global_10 = read_f32(platform::rel(0x807C_B644usize));
        write_u32(stack + 0x1C, (((field_4_3 >> 8) & 0xF) << 4) ^ 0x8000_0000);
        let global_11 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_B658usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_B658usize) + 4)));
        let local_20_2 = f64::from_bits((u64::from(read_u32(stack + 0x18)) << 32) | u64::from(read_u32(stack + 0x18 + 4)));
        write_f32(this + 0x5A4, global_10);
        write_f32(this + 0x5A8, fsubs(local_20_2, global_11));
    }
    let global_12 = read_f32(platform::rel(0x807C_B644usize));
    write_u32(stack + 0x14, (((field_4_3 >> 8) & 0xF) << 5) ^ 0x8000_0000);
    let global_13 = read_f32(platform::rel(0x807C_B654usize));
    let global_14 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_B658usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_B658usize) + 4)));
    let local_18_3 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    let field_4_4 = read_u32(this + 4);
    let global_15 = read_f32(platform::rel(0x807C_B650usize));
    let field_7f8349c8 = read_f32(((field_4_4.rotate_left(10) & 4).wrapping_add(platform::rel(0x807C_B638u32))) as usize);
    let global_16 = read_f32(platform::rel(0x807C_B64Cusize));
    write_f32(this + 0x5B8, field_7f8349c8);
    write_f32(this + 0x5BC, global_12);
    write_f32(this + 0x568, global_12);
    write_f32(this + 0x56C, global_12);
    write_f32(this + 0x570, fadds(f64::from(global_16), f64::from((f64::from(global_15) * f64::from(fsubs(local_18_3, global_14))) as f32)));
    write_f32(this + 0x574, global_13);
    write_f32(this + 0x318, fadds(f64::from(global_16), f64::from((f64::from(global_15) * f64::from(fsubs(local_18_3, global_14))) as f32)));
    write_f32(this + 0x31C, global_13);
    write_u32(this + 0x5B4, (field_4_4 >> 28) & 1);
    if (field_4_4 >> 28) & 1 != 0 {
        let pointer = read_u32(0x8042_A078) as usize;
        let global_17 = read_u32(0x8042_9D20);
        let field_0 = read_u32(pointer);
        let field_4_5 = read_u32(pointer + 4);
        let global_18 = read_u32(0x8042_9D24);
        if (field_4_5 & global_18) | (field_0 & global_17) != 0 {
            let method_call = platform::guest_fn!(0x800B_FFF0, fn(u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
            method_call((this + 0x57C) as u32, field_0, field_4_5, fadds(f64::from(global_16), f64::from((f64::from(global_15) * f64::from(fsubs(local_18_3, global_14))) as f32)), (f64::from(global_15) * f64::from(fsubs(local_18_3, global_14))) as f32, fsubs(local_18_3, global_14), global_12, field_7f8349c8);
            let object_394 = read_u32(this + 0x394) as usize;
            let method_2 = read_u32(object_394 + 0x18) as usize;
            call2(method_2, (this + 0x394) as u32, platform::rel(0x8082_D6D0u32));
            let field_5ac = read_f32(this + 0x5AC);
            let method_call = platform::guest_fn!(0x800C_0750, fn(u32, u32, f32) -> u32);
            method_call((this + 0x3D4) as u32, (this + 0xAC) as u32, field_5ac);
            return 1;
        }
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394_2 + 0x18) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
        method_call((this + 0x394) as u32, platform::rel(0x8082_D690u32), field_4_5, fadds(f64::from(global_16), f64::from((f64::from(global_15) * f64::from(fsubs(local_18_3, global_14))) as f32)), (f64::from(global_15) * f64::from(fsubs(local_18_3, global_14))) as f32, fsubs(local_18_3, global_14), global_12, field_7f8349c8);
    } else {
        let method_call = platform::guest_fn!(0x800B_FFF0, fn(u32, u32, f32, f32, f32, f32, f32) -> u32);
        method_call((this + 0x57C) as u32, (field_4_4 >> 28) & 1, fadds(f64::from(global_16), f64::from((f64::from(global_15) * f64::from(fsubs(local_18_3, global_14))) as f32)), (f64::from(global_15) * f64::from(fsubs(local_18_3, global_14))) as f32, fsubs(local_18_3, global_14), global_12, field_7f8349c8);
        let object_394_3 = read_u32(this + 0x394) as usize;
        let method_3 = read_u32(object_394_3 + 0x18) as usize;
        call2(method_3, (this + 0x394) as u32, platform::rel(0x8082_D6D0u32));
    }
    let field_5ac_2 = read_f32(this + 0x5AC);
    let method_call = platform::guest_fn!(0x800C_0750, fn(u32, u32, f32) -> u32);
    method_call((this + 0x3D4) as u32, (this + 0xAC) as u32, field_5ac_2);
    1
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806D4870` (`d_basesNP`), 232 bytes.
pub unsafe fn step_through_80064f50_806d4870(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4 = read_u32(this + 4);
    if field_4 >> 31 == 0 {
        let result = call2(0x8006_4F50, this as u32, 0);
        if result == 0 {
            let object_394 = read_u32(this + 0x394) as usize;
            let method_4 = read_u32(object_394 + 0x10) as usize;
            call1(method_4, (this + 0x394) as u32);
            call1(0x800B_FE90, (this + 0x57C) as u32);
            let field_5b0 = read_f32(this + 0x5B0);
            let field_5a0 = read_f32(this + 0x5A0);
            let global = read_f32(platform::rel(0x807C_B644usize));
            let field_588 = read_f32(this + 0x588);
            let field_58c = read_f32(this + 0x58C);
            let field_590 = read_f32(this + 0x590);
            write_f32(this + 0xAC, field_588);
            write_f32(this + 0xB0, field_58c);
            write_f32(this + 0xB4, field_590);
            write_f32(this + 0x554, fadds(f64::from(field_5b0), f64::from(field_5a0)));
            write_f32(this + 0x558, global);
            write_f32(this + 0xD0, fadds(f64::from(field_5b0), f64::from(field_5a0)));
            write_f32(this + 0xD4, global);
            write_f32(this + 0xD8, global);
            let object_508 = read_u32(this + 0x508) as usize;
            write_f32(stack, fadds(f64::from(field_5b0), f64::from(field_5a0)));
            let method_3 = read_u32(object_508 + 0xC) as usize;
            write_f32(stack + 4, global);
            let method_call = platform::guest_fn!(method_3, fn(u32, f32, f32, f32, f32) -> u32);
            method_call((this + 0x508) as u32, field_590, field_58c, field_588, fadds(f64::from(field_5b0), f64::from(field_5a0)));
            let field_ac = read_f32(this + 0xAC);
            let field_5a0_2 = read_f32(this + 0x5A0);
            let field_5ac = read_f32(this + 0x5AC);
            write_f32(this + 0xAC, fadds(f64::from(field_ac), f64::from(field_5a0_2)));
            let method_call = platform::guest_fn!(0x800C_0750, fn(u32, u32, f32, f32) -> u32);
            method_call((this + 0x3D4) as u32, (this + 0xAC) as u32, field_5ac, field_ac);
            return 1;
        }
    } else {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394_2 + 0x10) as usize;
        call1(method_2, (this + 0x394) as u32);
        call1(0x800B_FE90, (this + 0x57C) as u32);
        let field_5b0_2 = read_f32(this + 0x5B0);
        let field_5a0_3 = read_f32(this + 0x5A0);
        let global_2 = read_f32(platform::rel(0x807C_B644usize));
        let field_588_2 = read_f32(this + 0x588);
        let field_58c_2 = read_f32(this + 0x58C);
        let field_590_2 = read_f32(this + 0x590);
        write_f32(this + 0xAC, field_588_2);
        write_f32(this + 0xB0, field_58c_2);
        write_f32(this + 0xB4, field_590_2);
        write_f32(this + 0x554, fadds(f64::from(field_5b0_2), f64::from(field_5a0_3)));
        write_f32(this + 0x558, global_2);
        write_f32(this + 0xD0, fadds(f64::from(field_5b0_2), f64::from(field_5a0_3)));
        write_f32(this + 0xD4, global_2);
        write_f32(this + 0xD8, global_2);
        let object_508_2 = read_u32(this + 0x508) as usize;
        write_f32(stack, fadds(f64::from(field_5b0_2), f64::from(field_5a0_3)));
        let method = read_u32(object_508_2 + 0xC) as usize;
        write_f32(stack + 4, global_2);
        let method_call = platform::guest_fn!(method, fn(u32, f32, f32, f32, f32) -> u32);
        method_call((this + 0x508) as u32, field_590_2, field_58c_2, field_588_2, fadds(f64::from(field_5b0_2), f64::from(field_5a0_3)));
        let field_ac_2 = read_f32(this + 0xAC);
        let field_5a0_4 = read_f32(this + 0x5A0);
        let field_5ac_2 = read_f32(this + 0x5AC);
        write_f32(this + 0xAC, fadds(f64::from(field_ac_2), f64::from(field_5a0_4)));
        let method_call = platform::guest_fn!(0x800C_0750, fn(u32, u32, f32, f32) -> u32);
        method_call((this + 0x3D4) as u32, (this + 0xAC) as u32, field_5ac_2, field_ac_2);
    }
    1
}

/// Calls `0x800C07B0`.
///
/// # Original (untabled)
/// - Address: `0x806D4960` (`d_basesNP`), 60 bytes.
pub unsafe fn call_800c07b0_806d4960(this: usize) -> u32 {
    let field_586 = u32::from(read_u8(this + 0x586));
    if field_586 != 0 {
        call1(0x800C_07B0, (this + 0x3D4) as u32);
    }
    1
}

/// Calls `0x800645E0`.
///
/// # Original (untabled)
/// - Address: `0x806D49A0` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_800645e0_806d49a0(arg3: u32) -> u32 {
    let result = call1(0x8006_45E0, arg3);
    result
}

/// Calls `0x800DAED0`.
///
/// # Original (untabled)
/// - Address: `0x806D49B0` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_800daed0_806d49b0(arg3: u32) -> u32 {
    call1(0x800D_AED0, arg3.wrapping_add(0x508));
    1
}

/// Calls `0x800B55F0`.
///
/// # Original (untabled)
/// - Address: `0x806D49E0` (`d_basesNP`), 56 bytes.
pub unsafe fn forward_to_800b55f0_806d49e0(arg3: u32) -> u32 {
    let result = call2(0x800B_55F0, arg3.wrapping_add(0xAC), arg3.wrapping_add(0x568));
    (0u32.wrapping_sub(result) | result) >> 31
}

/// Stores 3 fields, starting at `+0x5A0`.
///
/// # Original (untabled)
/// - Address: `0x806D4B30` (`d_basesNP`), 28 bytes.
pub unsafe fn copy_into_5a0_806d4b30(this: usize) {
    let field_5c0 = u32::from(read_u8(this + 0x5C0));
    let global = read_f32(platform::rel(0x807C_B644usize));
    write_f32(this + 0x5A0, global);
    write_f32(this + 0x5BC, global);
    write_u8(this + 0x348, field_5c0 as u8);
}

/// Calls `0x800DAE80`.
///
/// # Original (untabled)
/// - Address: `0x806D4BF0` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800dae80_806d4bf0(arg3: u32) -> u32 {
    let result = call1(0x800D_AE80, arg3.wrapping_add(0x508));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806D4C00` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806d4c00() {
}

/// Stores 3 fields, starting at `+0xEC`.
///
/// # Original (untabled)
/// - Address: `0x806D4CF0` (`d_basesNP`), 36 bytes.
pub unsafe fn copy_into_ec_806d4cf0(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x807C_B644usize));
    let global_2 = read_f32(platform::rel(0x807C_B670usize));
    let global_3 = read_f32(platform::rel(0x807C_B674usize));
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF8, global_2);
    write_f32(this + 0x114, global_3);
    global_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806D4D20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806d4d20() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806D4DE0` (`d_basesNP`), 168 bytes.
pub unsafe fn step_through_800dae00_806d4de0(arg3: u32, arg4: u32) {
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

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806D4E90` (`d_basesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_806d4e90() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_AF78usize));
    let global_2 = read_u32(platform::rel(0x807F_AF7Cusize));
    let global_3 = read_u32(platform::rel(0x807F_AF80usize));
    let global_4 = read_u32(platform::rel(0x807F_AF84usize));
    let global_5 = read_u32(platform::rel(0x807F_AF88usize));
    let global_6 = read_u32(platform::rel(0x807F_AF8Cusize));
    let global_7 = read_u32(platform::rel(0x807F_AF90usize));
    let global_8 = read_u32(platform::rel(0x807F_AF94usize));
    let global_9 = read_u32(platform::rel(0x807F_AF98usize));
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
    method_call(platform::rel(0x8082_D690u32), platform::rel(0x807F_AFE4u32), platform::rel(0x807F_AF90u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_D690usize), platform::rel(0x807F_B048u32));
    write_u32(platform::rel(0x8082_D69Cusize), local_68);
    write_u32(platform::rel(0x8082_D6A0usize), local_6c);
    write_u32(platform::rel(0x8082_D6A4usize), local_70);
    write_u32(platform::rel(0x8082_D6A8usize), local_5c);
    write_u32(platform::rel(0x8082_D6ACusize), local_60);
    write_u32(platform::rel(0x8082_D6B0usize), local_64);
    write_u32(platform::rel(0x8082_D6B4usize), local_50);
    write_u32(platform::rel(0x8082_D6B8usize), local_54);
    write_u32(platform::rel(0x8082_D6BCusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_D690u32), platform::rel(0x806D_5110u32), platform::rel(0x8082_D680u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x807F_AF9Cusize));
    let global_11 = read_u32(platform::rel(0x807F_AFA0usize));
    let global_12 = read_u32(platform::rel(0x807F_AFA4usize));
    let global_13 = read_u32(platform::rel(0x807F_AFA8usize));
    let global_14 = read_u32(platform::rel(0x807F_AFACusize));
    let global_15 = read_u32(platform::rel(0x807F_AFB0usize));
    let global_16 = read_u32(platform::rel(0x807F_AFB4usize));
    let global_17 = read_u32(platform::rel(0x807F_AFB8usize));
    let global_18 = read_u32(platform::rel(0x807F_AFBCusize));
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
    method_call(platform::rel(0x8082_D6D0u32), platform::rel(0x807F_B008u32), platform::rel(0x807F_AFB4u32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_D6D0usize), platform::rel(0x807F_B048u32));
    write_u32(platform::rel(0x8082_D6DCusize), local_44);
    write_u32(platform::rel(0x8082_D6E0usize), local_48);
    write_u32(platform::rel(0x8082_D6E4usize), local_4c);
    write_u32(platform::rel(0x8082_D6E8usize), local_38);
    write_u32(platform::rel(0x8082_D6ECusize), local_3c);
    write_u32(platform::rel(0x8082_D6F0usize), local_40);
    write_u32(platform::rel(0x8082_D6F4usize), local_2c);
    write_u32(platform::rel(0x8082_D6F8usize), local_30);
    write_u32(platform::rel(0x8082_D6FCusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_D6D0u32), platform::rel(0x806D_5110u32), platform::rel(0x8082_D6C0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x807F_AFC0usize));
    let global_20 = read_u32(platform::rel(0x807F_AFC4usize));
    let global_21 = read_u32(platform::rel(0x807F_AFC8usize));
    let global_22 = read_u32(platform::rel(0x807F_AFCCusize));
    let global_23 = read_u32(platform::rel(0x807F_AFD0usize));
    let global_24 = read_u32(platform::rel(0x807F_AFD4usize));
    let global_25 = read_u32(platform::rel(0x807F_AFD8usize));
    let global_26 = read_u32(platform::rel(0x807F_AFDCusize));
    let global_27 = read_u32(platform::rel(0x807F_AFE0usize));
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
    method_call(platform::rel(0x8082_D710u32), platform::rel(0x807F_B028u32), platform::rel(0x807F_AFD8u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_D710usize), platform::rel(0x807F_B048u32));
    write_u32(platform::rel(0x8082_D71Cusize), local_20);
    write_u32(platform::rel(0x8082_D720usize), local_24);
    write_u32(platform::rel(0x8082_D724usize), local_28);
    write_u32(platform::rel(0x8082_D728usize), local_14);
    write_u32(platform::rel(0x8082_D72Cusize), local_18);
    write_u32(platform::rel(0x8082_D730usize), local_1c);
    write_u32(platform::rel(0x8082_D734usize), global_19);
    write_u32(platform::rel(0x8082_D738usize), local_c);
    write_u32(platform::rel(0x8082_D73Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8082_D710u32), platform::rel(0x806D_5110u32), platform::rel(0x8082_D700u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806D5170` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806d5170(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806D5200` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806d5200(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806D53B0` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_806d53b0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806D6C10` (`d_basesNP`), 320 bytes.
pub unsafe fn step_through_806d5680_806d6c10(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_B688usize));
    let global_2 = read_f32(platform::rel(0x807C_B710usize));
    let global_3 = read_f32(platform::rel(0x807C_B714usize));
    let global_4 = read_f32(platform::rel(0x807C_B718usize));
    let field_4 = read_u32(this + 4);
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_u8(this + 0xF0A, ((field_4 >> 4) & 0xF) as u8);
    write_u32(this + 0xEFC, (field_4.rotate_left(19) & 8).wrapping_add((field_4.rotate_left(24) & 0x30).wrapping_add(platform::rel(0x8082_D740u32))));
    write_f32(this + 0x320, global);
    write_f32(this + 0x324, global_2);
    write_f32(this + 0x318, global_3);
    write_f32(this + 0x31C, global_4);
    let method_call = platform::guest_fn!(platform::rel(0x806D_5680usize), fn(u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call(this as u32, field_4.rotate_left(19) & 8, field_4.rotate_left(24) & 0x30, (field_4 >> 4) & 0xF, platform::rel(0x807C_B680u32), global_3, global_2, global);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(this + 0xEF8, field_b0);
    let result_2 = call1(0x800B_2EE0, 0x0001_0000);
    write_u16(this + 0xF00, result_2 as u16);
    let result_3 = call1(0x800B_2EE0, 0x0001_0000);
    write_u16(this + 0xF02, result_3 as u16);
    call1(platform::rel(0x806D_5970usize), this as u32);
    call1(platform::rel(0x806D_5BB0usize), this as u32);
    call1(platform::rel(0x806D_5D00usize), this as u32);
    call2(0x8016_A000, (this + 0x3F4) as u32, (this + 0xEF0) as u32);
    if field_4 & 0x100 != 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x18) as usize;
        call2(method, (this + 0x394) as u32, platform::rel(0x8082_D790u32));
    } else {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394_2 + 0x18) as usize;
        call2(method_2, (this + 0x394) as u32, platform::rel(0x8082_D7D0u32));
    }
    call1(platform::rel(0x806D_58B0usize), this as u32);
    call1(platform::rel(0x806D_5F20usize), this as u32);
    call1(platform::rel(0x806D_5FB0usize), this as u32);
    call1(platform::rel(0x806D_61C0usize), this as u32);
    1
}

/// Stores 2 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x806D6E60` (`d_basesNP`), 20 bytes.
pub unsafe fn copy_into_e8_806d6e60(this: usize) {
    let global = read_f32(platform::rel(0x807C_B688usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806D6E80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806d6e80() {
}

/// Stores 2 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x806D6EF0` (`d_basesNP`), 24 bytes.
pub unsafe fn copy_into_e8_806d6ef0(this: usize) {
    let object_efc = read_u32(this + 0xEFC) as usize;
    let field_0 = read_f32(object_efc);
    write_f32(this + 0xE8, field_0);
    let field_4 = read_f32(object_efc + 4);
    write_f32(this + 0xEC, field_4);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806D6F10` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806d6f10() {
}

/// Stores 2 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x806D6FA0` (`d_basesNP`), 20 bytes.
pub unsafe fn copy_into_e8_806d6fa0(this: usize) {
    let global = read_f32(platform::rel(0x807C_B688usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806D6FC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806d6fc0() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806D7110` (`d_basesNP`), 732 bytes.
pub unsafe fn step_through_8015f7c0_806d7110() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_B71Cusize));
    let global_2 = read_f32(platform::rel(0x807C_B688usize));
    let global_3 = read_f32(platform::rel(0x807C_B720usize));
    let global_4 = read_f32(platform::rel(0x807C_B684usize));
    let global_5 = read_f32(platform::rel(0x807C_B724usize));
    let global_6 = read_u32(platform::rel(0x807F_B210usize));
    let global_7 = read_u32(platform::rel(0x807F_B214usize));
    let global_8 = read_u32(platform::rel(0x807F_B218usize));
    let global_9 = read_u32(platform::rel(0x807F_B21Cusize));
    let global_10 = read_u32(platform::rel(0x807F_B220usize));
    let global_11 = read_u32(platform::rel(0x807F_B224usize));
    let global_12 = read_u32(platform::rel(0x807F_B228usize));
    let global_13 = read_u32(platform::rel(0x807F_B22Cusize));
    let global_14 = read_u32(platform::rel(0x807F_B230usize));
    write_f32(platform::rel(0x8082_D740usize), global);
    write_f32(platform::rel(0x8082_D744usize), global_2);
    write_f32(platform::rel(0x8082_D748usize), global_3);
    write_f32(platform::rel(0x8082_D74Cusize), global_2);
    write_f32(platform::rel(0x8082_D750usize), global_4);
    write_f32(platform::rel(0x8082_D754usize), global_2);
    write_f32(platform::rel(0x8082_D758usize), global_5);
    write_f32(platform::rel(0x8082_D75Cusize), global_2);
    write_f32(platform::rel(0x8082_D760usize), global_2);
    write_f32(platform::rel(0x8082_D764usize), global);
    write_f32(platform::rel(0x8082_D768usize), global_2);
    write_f32(platform::rel(0x8082_D76Cusize), global_3);
    write_f32(platform::rel(0x8082_D770usize), global_2);
    write_f32(platform::rel(0x8082_D774usize), global_4);
    write_f32(platform::rel(0x8082_D778usize), global_2);
    write_f32(platform::rel(0x8082_D77Cusize), global_5);
    write_u32(stack + 0x48, global_6);
    write_u32(stack + 0x4C, global_7);
    write_u32(stack + 0x50, global_8);
    write_u32(stack + 0x54, global_9);
    write_u32(stack + 0x58, global_10);
    write_u32(stack + 0x5C, global_11);
    write_u32(stack + 0x60, global_12);
    write_u32(stack + 0x64, global_13);
    write_u32(stack + 0x68, global_14);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call(platform::rel(0x8082_D790u32), platform::rel(0x807F_B27Cu32), platform::rel(0x807F_B228u32), global_13, global_12, global_11, global_10, global_9, global_4, global_3, global_2, global);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_D790usize), platform::rel(0x807F_B2DCu32));
    write_u32(platform::rel(0x8082_D79Cusize), local_68);
    write_u32(platform::rel(0x8082_D7A0usize), local_6c);
    write_u32(platform::rel(0x8082_D7A4usize), local_70);
    write_u32(platform::rel(0x8082_D7A8usize), local_5c);
    write_u32(platform::rel(0x8082_D7ACusize), local_60);
    write_u32(platform::rel(0x8082_D7B0usize), local_64);
    write_u32(platform::rel(0x8082_D7B4usize), local_50);
    write_u32(platform::rel(0x8082_D7B8usize), local_54);
    write_u32(platform::rel(0x8082_D7BCusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_D790u32), platform::rel(0x806D_73F0u32), platform::rel(0x8082_D780u32), local_54, local_50, local_64, local_60, local_5c);
    let global_15 = read_u32(platform::rel(0x807F_B234usize));
    let global_16 = read_u32(platform::rel(0x807F_B238usize));
    let global_17 = read_u32(platform::rel(0x807F_B23Cusize));
    let global_18 = read_u32(platform::rel(0x807F_B240usize));
    let global_19 = read_u32(platform::rel(0x807F_B244usize));
    let global_20 = read_u32(platform::rel(0x807F_B248usize));
    let global_21 = read_u32(platform::rel(0x807F_B24Cusize));
    let global_22 = read_u32(platform::rel(0x807F_B250usize));
    let global_23 = read_u32(platform::rel(0x807F_B254usize));
    write_u32(stack + 0x24, global_15);
    write_u32(stack + 0x28, global_16);
    write_u32(stack + 0x2C, global_17);
    write_u32(stack + 0x30, global_18);
    write_u32(stack + 0x34, global_19);
    write_u32(stack + 0x38, global_20);
    write_u32(stack + 0x3C, global_21);
    write_u32(stack + 0x40, global_22);
    write_u32(stack + 0x44, global_23);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_D7D0u32), platform::rel(0x807F_B29Cu32), platform::rel(0x807F_B24Cu32), global_22, global_21, global_20, global_19, global_18);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_D7D0usize), platform::rel(0x807F_B2DCu32));
    write_u32(platform::rel(0x8082_D7DCusize), local_44);
    write_u32(platform::rel(0x8082_D7E0usize), local_48);
    write_u32(platform::rel(0x8082_D7E4usize), local_4c);
    write_u32(platform::rel(0x8082_D7E8usize), local_38);
    write_u32(platform::rel(0x8082_D7ECusize), local_3c);
    write_u32(platform::rel(0x8082_D7F0usize), local_40);
    write_u32(platform::rel(0x8082_D7F4usize), local_2c);
    write_u32(platform::rel(0x8082_D7F8usize), local_30);
    write_u32(platform::rel(0x8082_D7FCusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_D7D0u32), platform::rel(0x806D_73F0u32), platform::rel(0x8082_D7C0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_24 = read_u32(platform::rel(0x807F_B258usize));
    let global_25 = read_u32(platform::rel(0x807F_B25Cusize));
    let global_26 = read_u32(platform::rel(0x807F_B260usize));
    let global_27 = read_u32(platform::rel(0x807F_B264usize));
    let global_28 = read_u32(platform::rel(0x807F_B268usize));
    let global_29 = read_u32(platform::rel(0x807F_B26Cusize));
    let global_30 = read_u32(platform::rel(0x807F_B270usize));
    let global_31 = read_u32(platform::rel(0x807F_B274usize));
    let global_32 = read_u32(platform::rel(0x807F_B278usize));
    write_u32(stack, global_24);
    write_u32(stack + 4, global_25);
    write_u32(stack + 8, global_26);
    write_u32(stack + 0xC, global_27);
    write_u32(stack + 0x10, global_28);
    write_u32(stack + 0x14, global_29);
    write_u32(stack + 0x18, global_30);
    write_u32(stack + 0x1C, global_31);
    write_u32(stack + 0x20, global_32);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_D810u32), platform::rel(0x807F_B2BCu32), platform::rel(0x807F_B270u32), global_31, global_30, global_29, global_28, global_27);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_D810usize), platform::rel(0x807F_B2DCu32));
    write_u32(platform::rel(0x8082_D81Cusize), local_20);
    write_u32(platform::rel(0x8082_D820usize), local_24);
    write_u32(platform::rel(0x8082_D824usize), local_28);
    write_u32(platform::rel(0x8082_D828usize), local_14);
    write_u32(platform::rel(0x8082_D82Cusize), local_18);
    write_u32(platform::rel(0x8082_D830usize), local_1c);
    write_u32(platform::rel(0x8082_D834usize), global_24);
    write_u32(platform::rel(0x8082_D838usize), local_c);
    write_u32(platform::rel(0x8082_D83Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8082_D810u32), platform::rel(0x806D_73F0u32), platform::rel(0x8082_D800u32), local_c, global_24, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806D7450` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806d7450(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806D74E0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806d74e0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806D7610` (`d_basesNP`), 796 bytes.
pub unsafe fn step_through_800437d0_806d7610(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    write_u32(stack + 0x10, 0x4330_0000);
    write_u32(stack + 0x18, 0x4330_0000);
    call2(0x8004_37D0, (this + 0xDC) as u32, (this + 0xB4) as u32);
    let field_4 = read_u32(this + 4);
    write_u16(this + 0x100, 0);
    let chosen: u32;
    if (((field_4 & 0xF).wrapping_add(1)) as i32) < (2u32 as i32) {
        chosen = 2;
    } else {
        chosen = (field_4 & 0xF).wrapping_add(1);
    }
    let global = read_f32(platform::rel(0x807C_B768usize));
    write_u32(stack + 0x14, (chosen << 4) ^ 0x8000_0000);
    let global_2 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_B780usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_B780usize) + 4)));
    let local_18 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    write_f32(stack, global);
    write_f32(stack + 4, global);
    write_f32(this + 0x58C, fsubs(local_18, global_2));
    write_f32(stack + 8, global);
    let chosen_2: u32;
    if (field_4 >> 20) & 0xF == 1 {
        chosen_2 = 1;
    } else {
        let chosen_3: u32;
        if (field_4 >> 20) & 0xF == 2 {
            chosen_3 = 4;
        } else {
            chosen_3 = 0;
        }
        chosen_2 = chosen_3;
    }
    let local_8 = read_f32(stack);
    let local_c = read_f32(stack + 4);
    let local_10 = read_f32(stack + 8);
    write_u32(this + 0x500, chosen);
    write_f32(this + 0x4CC, local_8);
    write_f32(this + 0x4D0, local_c);
    write_f32(this + 0x4D4, local_10);
    write_u32(this + 0x504, chosen_2);
    write_u16(this + 0x4F0, 0);
    write_u16(this + 0x4F2, 0);
    write_u16(this + 0x4F4, 0);
    let method_call = platform::guest_fn!(0x800C_06C0, fn(u32, u32, f32, f32) -> u32);
    method_call((this + 0x3D4) as u32, chosen_2, local_c, local_8);
    call1(0x800B_FE70, (this + 0x56C) as u32);
    let global_3 = read_f32(platform::rel(0x807C_B768usize));
    write_u32(stack + 0x1C, (chosen << 3) ^ 0x8000_0000);
    let global_4 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_B780usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_B780usize) + 4)));
    write_u32(stack + 0x14, chosen ^ 0x8000_0000);
    let local_20 = f64::from_bits((u64::from(read_u32(stack + 0x18)) << 32) | u64::from(read_u32(stack + 0x18 + 4)));
    let local_18_2 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    let global_5 = read_f32(platform::rel(0x807C_B770usize));
    let global_6 = read_f32(0x8042_B7A8);
    let global_7 = read_f32(platform::rel(0x807C_B76Cusize));
    write_f32(this + 0xD0, fsubs(local_20, global_4));
    write_f32(this + 0xD4, global_3);
    write_f32(this + 0xDC, (f64::from(global_7) * f64::from(fsubs(local_18_2, global_4))) as f32);
    write_f32(this + 0xD8, global_3);
    let method_call = platform::guest_fn!(0x800D_B180, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x508) as u32, this as u32, 0, 1, 0, fsubs(local_20, global_4), global_3, global_6, fadds(f64::from(global_5), f64::from(fsubs(local_20, global_4))), -(fadds(f64::from(global_5), f64::from(fsubs(local_20, global_4)))));
    let global_8 = u32::from(read_u8(0x8042_9D28));
    write_u8(this + 0x552, global_8 as u8);
    call1(0x800D_AE80, (this + 0x508) as u32);
    let field_4_2 = read_u32(this + 4);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let global_9 = read_f32(platform::rel(0x807C_B768usize));
    let global_10 = read_f32(platform::rel(0x807C_B774usize));
    let global_11 = read_f32(platform::rel(0x807C_B778usize));
    write_f32(this + 0x578, field_ac);
    write_f32(this + 0x57C, field_b0);
    write_f32(this + 0x580, field_b4);
    write_f32(this + 0x320, fsubs(local_20, global_4));
    write_f32(this + 0x324, global_9);
    write_f32(this + 0x318, global_10);
    write_f32(this + 0x31C, global_11);
    write_u8(this + 0x599, ((field_4_2 >> 16) & 1) as u8);
    write_u8(this + 0x598, ((field_4_2 >> 16) & 1) as u8);
    if (field_4_2 >> 16) & 1 != 0 {
        let global_12 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_B780usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_B780usize) + 4)));
        write_f32(this + 0x588, global_9);
        write_u32(stack + 0x1C, (0u32.wrapping_sub(((field_4_2 >> 8) & 0xF) << 4)) ^ 0x8000_0000);
        let local_20_2 = f64::from_bits((u64::from(read_u32(stack + 0x18)) << 32) | u64::from(read_u32(stack + 0x18 + 4)));
        write_f32(this + 0x584, fsubs(local_20_2, global_12));
    } else {
        let global_13 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_B780usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_B780usize) + 4)));
        write_u32(stack + 0x14, (((field_4_2 >> 8) & 0xF) << 4) ^ 0x8000_0000);
        let local_18_3 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
        write_f32(this + 0x584, global_9);
        write_f32(this + 0x588, fsubs(local_18_3, global_13));
    }
    let field_584 = read_f32(this + 0x584);
    let field_b0_2 = read_f32(this + 0xB0);
    let field_588 = read_f32(this + 0x588);
    let field_7f8348a0 = read_f32(((field_4_2.rotate_left(10) & 4).wrapping_add(platform::rel(0x807C_B760u32))) as usize);
    write_f32(this + 0x590, field_7f8348a0);
    write_f32(this + 0x584, fadds(f64::from(field_584), f64::from(field_b0_2)));
    write_f32(this + 0x588, fadds(f64::from(field_588), f64::from(field_b0_2)));
    write_u32(this + 0x594, (field_4_2 >> 28) & 1);
    if (field_4_2 >> 28) & 1 != 0 {
        let pointer = read_u32(0x8042_A078) as usize;
        let global_14 = read_u32(0x8042_9D20);
        let field_0 = read_u32(pointer);
        let field_4_3 = read_u32(pointer + 4);
        let global_15 = read_u32(0x8042_9D24);
        if (field_4_3 & global_15) | (field_0 & global_14) != 0 {
            let method_call = platform::guest_fn!(0x800B_FFF0, fn(u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
            method_call((this + 0x56C) as u32, field_0, field_4_3, fadds(f64::from(field_588), f64::from(field_b0_2)), fadds(f64::from(field_584), f64::from(field_b0_2)), field_b0_2, field_b0, field_ac);
            let object_394 = read_u32(this + 0x394) as usize;
            let method_2 = read_u32(object_394 + 0x18) as usize;
            call2(method_2, (this + 0x394) as u32, platform::rel(0x8082_D8A8u32));
            let field_58c = read_f32(this + 0x58C);
            let method_call = platform::guest_fn!(0x800C_0750, fn(u32, u32, f32) -> u32);
            method_call((this + 0x3D4) as u32, (this + 0xAC) as u32, field_58c);
            return 1;
        }
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394_2 + 0x18) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
        method_call((this + 0x394) as u32, platform::rel(0x8082_D868u32), field_4_3, fadds(f64::from(field_588), f64::from(field_b0_2)), fadds(f64::from(field_584), f64::from(field_b0_2)), field_b0_2, field_b0, field_ac);
    } else {
        let method_call = platform::guest_fn!(0x800B_FFF0, fn(u32, u32, f32, f32, f32, f32, f32) -> u32);
        method_call((this + 0x56C) as u32, (field_4_2 >> 28) & 1, fadds(f64::from(field_588), f64::from(field_b0_2)), fadds(f64::from(field_584), f64::from(field_b0_2)), field_b0_2, field_b0, field_ac);
        let object_394_3 = read_u32(this + 0x394) as usize;
        let method_3 = read_u32(object_394_3 + 0x18) as usize;
        call2(method_3, (this + 0x394) as u32, platform::rel(0x8082_D8A8u32));
    }
    let field_58c_2 = read_f32(this + 0x58C);
    let method_call = platform::guest_fn!(0x800C_0750, fn(u32, u32, f32) -> u32);
    method_call((this + 0x3D4) as u32, (this + 0xAC) as u32, field_58c_2);
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806D7930` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_80064f50_806d7930(this: usize) -> u32 {
    let result = call2(0x8006_4F50, this as u32, 0);
    if result == 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394 + 0x10) as usize;
        call1(method_2, (this + 0x394) as u32);
        call1(0x800B_FE90, (this + 0x56C) as u32);
        let object_508 = read_u32(this + 0x508) as usize;
        let method = read_u32(object_508 + 0xC) as usize;
        call1(method, (this + 0x508) as u32);
        let field_58c = read_f32(this + 0x58C);
        let method_call = platform::guest_fn!(0x800C_0750, fn(u32, u32, f32) -> u32);
        method_call((this + 0x3D4) as u32, (this + 0xAC) as u32, field_58c);
    }
    1
}

/// Calls `0x800C07B0`.
///
/// # Original (untabled)
/// - Address: `0x806D79C0` (`d_basesNP`), 60 bytes.
pub unsafe fn call_800c07b0_806d79c0(this: usize) -> u32 {
    let field_576 = u32::from(read_u8(this + 0x576));
    if field_576 != 0 {
        call1(0x800C_07B0, (this + 0x3D4) as u32);
    }
    1
}

/// Calls `0x800DAED0`.
///
/// # Original (untabled)
/// - Address: `0x806D7A00` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_800daed0_806d7a00(arg3: u32) -> u32 {
    call1(0x800D_AED0, arg3.wrapping_add(0x508));
    1
}

/// Calls `0x800BFF90`.
///
/// # Original (untabled)
/// - Address: `0x806D7B40` (`d_basesNP`), 40 bytes.
pub unsafe fn call_800bff90_806d7b40(this: usize) -> u32 {
    let field_578 = read_f32(this + 0x578);
    let field_57c = read_f32(this + 0x57C);
    let field_580 = read_f32(this + 0x580);
    let field_599 = u32::from(read_u8(this + 0x599));
    write_f32(this + 0xAC, field_578);
    write_f32(this + 0xB0, field_57c);
    write_f32(this + 0xB4, field_580);
    write_u8(this + 0x598, field_599 as u8);
    let method_call = platform::guest_fn!(0x800B_FF90, fn(u32, f32, f32) -> u32);
    let result = method_call((this + 0x56C) as u32, field_57c, field_578);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806D7C30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806d7c30() {
}

/// Stores 3 fields, starting at `+0xEC`.
///
/// # Original (untabled)
/// - Address: `0x806D7D20` (`d_basesNP`), 36 bytes.
pub unsafe fn copy_into_ec_806d7d20(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x807C_B768usize));
    let global_2 = read_f32(platform::rel(0x807C_B798usize));
    let global_3 = read_f32(platform::rel(0x807C_B79Cusize));
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF8, global_2);
    write_f32(this + 0x114, global_3);
    global_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806D7D50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806d7d50() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806D7E10` (`d_basesNP`), 168 bytes.
pub unsafe fn step_through_800dae00_806d7e10(arg3: u32, arg4: u32) {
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

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806D7EC0` (`d_basesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_806d7ec0() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_B410usize));
    let global_2 = read_u32(platform::rel(0x807F_B414usize));
    let global_3 = read_u32(platform::rel(0x807F_B418usize));
    let global_4 = read_u32(platform::rel(0x807F_B41Cusize));
    let global_5 = read_u32(platform::rel(0x807F_B420usize));
    let global_6 = read_u32(platform::rel(0x807F_B424usize));
    let global_7 = read_u32(platform::rel(0x807F_B428usize));
    let global_8 = read_u32(platform::rel(0x807F_B42Cusize));
    let global_9 = read_u32(platform::rel(0x807F_B430usize));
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
    method_call(platform::rel(0x8082_D868u32), platform::rel(0x807F_B47Cu32), platform::rel(0x807F_B428u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_D868usize), platform::rel(0x807F_B4E0u32));
    write_u32(platform::rel(0x8082_D874usize), local_68);
    write_u32(platform::rel(0x8082_D878usize), local_6c);
    write_u32(platform::rel(0x8082_D87Cusize), local_70);
    write_u32(platform::rel(0x8082_D880usize), local_5c);
    write_u32(platform::rel(0x8082_D884usize), local_60);
    write_u32(platform::rel(0x8082_D888usize), local_64);
    write_u32(platform::rel(0x8082_D88Cusize), local_50);
    write_u32(platform::rel(0x8082_D890usize), local_54);
    write_u32(platform::rel(0x8082_D894usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_D868u32), platform::rel(0x806D_8140u32), platform::rel(0x8082_D858u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x807F_B434usize));
    let global_11 = read_u32(platform::rel(0x807F_B438usize));
    let global_12 = read_u32(platform::rel(0x807F_B43Cusize));
    let global_13 = read_u32(platform::rel(0x807F_B440usize));
    let global_14 = read_u32(platform::rel(0x807F_B444usize));
    let global_15 = read_u32(platform::rel(0x807F_B448usize));
    let global_16 = read_u32(platform::rel(0x807F_B44Cusize));
    let global_17 = read_u32(platform::rel(0x807F_B450usize));
    let global_18 = read_u32(platform::rel(0x807F_B454usize));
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
    method_call(platform::rel(0x8082_D8A8u32), platform::rel(0x807F_B4A0u32), platform::rel(0x807F_B44Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_D8A8usize), platform::rel(0x807F_B4E0u32));
    write_u32(platform::rel(0x8082_D8B4usize), local_44);
    write_u32(platform::rel(0x8082_D8B8usize), local_48);
    write_u32(platform::rel(0x8082_D8BCusize), local_4c);
    write_u32(platform::rel(0x8082_D8C0usize), local_38);
    write_u32(platform::rel(0x8082_D8C4usize), local_3c);
    write_u32(platform::rel(0x8082_D8C8usize), local_40);
    write_u32(platform::rel(0x8082_D8CCusize), local_2c);
    write_u32(platform::rel(0x8082_D8D0usize), local_30);
    write_u32(platform::rel(0x8082_D8D4usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_D8A8u32), platform::rel(0x806D_8140u32), platform::rel(0x8082_D898u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x807F_B458usize));
    let global_20 = read_u32(platform::rel(0x807F_B45Cusize));
    let global_21 = read_u32(platform::rel(0x807F_B460usize));
    let global_22 = read_u32(platform::rel(0x807F_B464usize));
    let global_23 = read_u32(platform::rel(0x807F_B468usize));
    let global_24 = read_u32(platform::rel(0x807F_B46Cusize));
    let global_25 = read_u32(platform::rel(0x807F_B470usize));
    let global_26 = read_u32(platform::rel(0x807F_B474usize));
    let global_27 = read_u32(platform::rel(0x807F_B478usize));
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
    method_call(platform::rel(0x8082_D8E8u32), platform::rel(0x807F_B4C0u32), platform::rel(0x807F_B470u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_D8E8usize), platform::rel(0x807F_B4E0u32));
    write_u32(platform::rel(0x8082_D8F4usize), local_20);
    write_u32(platform::rel(0x8082_D8F8usize), local_24);
    write_u32(platform::rel(0x8082_D8FCusize), local_28);
    write_u32(platform::rel(0x8082_D900usize), local_14);
    write_u32(platform::rel(0x8082_D904usize), local_18);
    write_u32(platform::rel(0x8082_D908usize), local_1c);
    write_u32(platform::rel(0x8082_D90Cusize), global_19);
    write_u32(platform::rel(0x8082_D910usize), local_c);
    write_u32(platform::rel(0x8082_D914usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8082_D8E8u32), platform::rel(0x806D_8140u32), platform::rel(0x8082_D8D8u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806D81A0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806d81a0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806D8230` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806d8230(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806D8360` (`d_basesNP`), 684 bytes.
pub unsafe fn step_through_800437d0_806d8360(this: usize) -> u32 {
    // The original's frame of 0x60 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_u32(stack + 0x20, 0x4330_0000);
    let field_4 = read_u32(this + 4);
    write_u32(stack + 0x28, 0x4330_0000);
    write_f32(this + 0x574, field_ac);
    write_f32(this + 0x578, field_b0);
    write_f32(this + 0x57C, field_b4);
    let method_call = platform::guest_fn!(0x8004_37D0, fn(u32, u32, f32, f32) -> u32);
    method_call((this + 0xDC) as u32, (this + 0xB4) as u32, field_b0, field_ac);
    if (field_4 >> 4) & 0xF != 0 {
        let global = read_f32(platform::rel(0x807C_B7A8usize));
        write_f32(this + 0xB4, global);
    }
    let global_2 = read_f32(platform::rel(0x807C_B7ACusize));
    write_f32(this + 0x114, global_2);
    let chosen: u32;
    if (field_4 & 0xF).wrapping_add(1) < 2 {
        chosen = 2;
    } else {
        chosen = (field_4 & 0xF).wrapping_add(1);
    }
    let global_3 = read_f32(platform::rel(0x807C_B7ACusize));
    write_u32(stack + 0x24, chosen << 1);
    let global_4 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_B7C8usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_B7C8usize) + 4)));
    write_u32(stack + 0x2C, (chosen << 1) << 3);
    let local_28 = f64::from_bits((u64::from(read_u32(stack + 0x20)) << 32) | u64::from(read_u32(stack + 0x20 + 4)));
    let local_30 = f64::from_bits((u64::from(read_u32(stack + 0x28)) << 32) | u64::from(read_u32(stack + 0x28 + 4)));
    let global_5 = read_f32(platform::rel(0x807C_B7B0usize));
    write_f32(stack + 0x14, global_3);
    write_f32(stack + 0x18, global_3);
    write_f32(this + 0x580, (f64::from(global_5) * f64::from(fsubs(local_28, global_4))) as f32);
    write_f32(stack + 0x10, -(fsubs(local_30, global_4)));
    let chosen_2: u32;
    if (field_4 >> 12) & 0xF == 0 {
        chosen_2 = 0;
    } else {
        let chosen_3: u32;
        if (field_4 >> 12) & 0xF == 1 {
            chosen_3 = 1;
        } else {
            let chosen_4: u32;
            if (field_4 >> 12) & 0xF == 2 {
                chosen_4 = 4;
            } else {
                chosen_4 = 0;
            }
            chosen_3 = chosen_4;
        }
        chosen_2 = chosen_3;
    }
    let local_18 = read_f32(stack + 0x10);
    let local_1c = read_f32(stack + 0x14);
    let local_20 = read_f32(stack + 0x18);
    write_u32(this + 0x500, chosen << 1);
    write_f32(this + 0x4CC, local_18);
    write_f32(this + 0x4D0, local_1c);
    write_f32(this + 0x4D4, local_20);
    write_u32(this + 0x504, chosen_2);
    write_u16(this + 0x4F0, 0);
    write_u16(this + 0x4F2, 0);
    write_u16(this + 0x4F4, 0);
    let method_call = platform::guest_fn!(0x800C_06C0, fn(u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x3D4) as u32, chosen_2, local_1c, local_18, fsubs(local_28, global_4), global_4 as f32);
    let global_6 = read_f32(platform::rel(0x807C_B7B4usize));
    let global_7 = read_f32(platform::rel(0x807C_B7ACusize));
    let global_8 = read_f32(0x8042_B7A8);
    let global_9 = u32::from(read_u8(0x8042_9D28));
    write_u8(this + 0x552, global_9 as u8);
    let method_call = platform::guest_fn!(0x800D_B180, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x508) as u32, this as u32, 0, 1, 0, global_7, global_7, global_8, fadds(f64::from(global_6), f64::from(fsubs(local_30, global_4))), -(fadds(f64::from(global_6), f64::from(fsubs(local_30, global_4)))));
    write_u32(stack + 0x24, chosen << 1);
    let global_10 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_B7C8usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_B7C8usize) + 4)));
    let local_28_2 = f64::from_bits((u64::from(read_u32(stack + 0x20)) << 32) | u64::from(read_u32(stack + 0x20 + 4)));
    let global_11 = read_f32(platform::rel(0x807C_B7B8usize));
    write_u32(this + 0x544, 0x0010_0000);
    write_f32(this + 0xDC, (f64::from(global_11) * f64::from(fsubs(local_28_2, global_10))) as f32);
    let chosen_5: f32;
    if (field_4 >> 20) & 0xF == 1 {
        write_u32(stack + 0x2C, (field_4 >> 20) & 0xF);
        let global_12 = read_f32(platform::rel(0x807C_B7BCusize));
        let local_30_2 = f64::from_bits((u64::from(read_u32(stack + 0x28)) << 32) | u64::from(read_u32(stack + 0x28 + 4)));
        let global_13 = read_f32(platform::rel(0x807C_B7B0usize));
        write_f32(this + 0x584, (f64::from(global_13) * f64::from((f64::from(global_12) * f64::from(fsubs(local_30_2, global_10))) as f32)) as f32);
        chosen_5 = (f64::from(global_12) * f64::from(fsubs(local_30_2, global_10))) as f32;
    } else {
        write_u32(stack + 0x24, (field_4 >> 20) & 0xF);
        let global_14 = read_f32(platform::rel(0x807C_B7B0usize));
        let local_28_3 = f64::from_bits((u64::from(read_u32(stack + 0x20)) << 32) | u64::from(read_u32(stack + 0x20 + 4)));
        write_f32(this + 0x584, (f64::from(global_14) * f64::from((f64::from(global_14) * f64::from(fsubs(local_28_3, global_10))) as f32)) as f32);
        chosen_5 = global_14;
    }
    write_u32(this + 0x588, (field_4 >> 8) & 1);
    if (field_4 >> 8) & 1 != 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x18) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32, f32) -> u32);
        method_call((this + 0x394) as u32, platform::rel(0x8082_D928u32), chosen_5, 0.0, global_10 as f32);
    } else {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394_2 + 0x18) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32, f32, f32) -> u32);
        method_call((this + 0x394) as u32, platform::rel(0x8082_D968u32), chosen_5, 0.0, global_10 as f32);
    }
    let field_580 = read_f32(this + 0x580);
    let method_call = platform::guest_fn!(0x800C_0750, fn(u32, u32, f32) -> u32);
    method_call((this + 0x3D4) as u32, (this + 0xAC) as u32, field_580);
    let global_15 = read_f32(platform::rel(0x807C_B7C0usize));
    let global_16 = read_f32(0x8042_BB0C);
    let global_17 = read_f32(0x8042_BB08);
    write_f32(this + 0x338, fadds(f64::from(global_15), f64::from(global_16)));
    write_f32(this + 0x33C, fadds(f64::from(global_15), f64::from(global_16)));
    write_f32(this + 0x340, fadds(f64::from(global_15), f64::from(global_17)));
    write_f32(this + 0x344, fadds(f64::from(global_15), f64::from(global_17)));
    write_f32(stack, fadds(f64::from(global_15), f64::from(global_16)));
    write_f32(stack + 4, fadds(f64::from(global_15), f64::from(global_16)));
    write_f32(stack + 8, fadds(f64::from(global_15), f64::from(global_17)));
    write_f32(stack + 0xC, fadds(f64::from(global_15), f64::from(global_17)));
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806D8610` (`d_basesNP`), 104 bytes.
pub unsafe fn step_through_80064f50_806d8610(this: usize) -> u32 {
    let result = call2(0x8006_4F50, this as u32, 0);
    if result == 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x10) as usize;
        call1(method, (this + 0x394) as u32);
        let field_580 = read_f32(this + 0x580);
        let method_call = platform::guest_fn!(0x800C_0750, fn(u32, u32, f32) -> u32);
        method_call((this + 0x3D4) as u32, (this + 0xAC) as u32, field_580);
    }
    1
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806D8680` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_0_806d8680(arg3: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg3 as usize, Descriptor::new(arg3.wrapping_add(0x568) as usize));
    call1(member, receiver as u32);
    1
}

/// Calls `0x800DAED0`.
///
/// # Original (untabled)
/// - Address: `0x806D86B0` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_800daed0_806d86b0(arg3: u32) -> u32 {
    call1(0x800D_AED0, arg3.wrapping_add(0x508));
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806D8900` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806d8900() {
}

/// Calls `0x800C07B0`.
///
/// # Original (untabled)
/// - Address: `0x806D8910` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c07b0_806d8910(arg3: u32) -> u32 {
    let result = call1(0x800C_07B0, arg3.wrapping_add(0x3D4));
    result
}

/// Stores 9 fields, starting at `+0x56C`.
///
/// # Original (untabled)
/// - Address: `0x806D8920` (`d_basesNP`), 76 bytes.
pub unsafe fn copy_into_56c_806d8920(this: usize) -> f32 {
    let global = read_u32(platform::rel(0x807F_B524usize));
    let field_574 = read_f32(this + 0x574);
    let global_2 = read_u32(platform::rel(0x807F_B528usize));
    write_u32(this + 0x56C, global_2);
    let field_578 = read_f32(this + 0x578);
    write_u32(this + 0x568, global);
    let field_57c = read_f32(this + 0x57C);
    let global_3 = read_u32(platform::rel(0x807F_B52Cusize));
    let global_4 = read_f32(platform::rel(0x807C_B7ACusize));
    write_u32(this + 0x570, global_3);
    write_f32(this + 0xAC, field_574);
    write_f32(this + 0xB0, field_578);
    write_f32(this + 0xB4, field_57c);
    write_f32(this + 0xE8, global_4);
    write_f32(this + 0xEC, global_4);
    write_f32(this + 0xF0, global_4);
    field_57c
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806D8970` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806d8970() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806D8980` (`d_basesNP`), 68 bytes.
pub unsafe fn call_slot_18_806d8980(this: usize) -> u32 {
    let field_358 = read_u32(this + 0x358);
    let pointer = read_u32(0x8042_A078) as usize;
    let field_35c = read_u32(this + 0x35C);
    let field_0 = read_u32(pointer);
    let field_4 = read_u32(pointer + 4);
    if (field_4 & field_35c) | (field_0 & field_358) == 0 {
        return this as u32;
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call4(method, (this + 0x394) as u32, platform::rel(0x8082_D968u32), field_0, field_4);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806D8A30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806d8a30() {
}

/// Stores 6 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x806D8B10` (`d_basesNP`), 108 bytes.
pub unsafe fn copy_into_e8_806d8b10(this: usize) -> f32 {
    let field_4 = read_u32(this + 4);
    let chosen: u32;
    if (field_4 >> 24) & 3 >= 3 {
        chosen = 2;
    } else {
        chosen = (field_4 >> 24) & 3;
    }
    let chosen_2: u32;
    if (field_4 >> 16) & 7 <= 4 {
        chosen_2 = (field_4 >> 16) & 7;
    } else {
        chosen_2 = 4;
    }
    let field_4_2 = read_f32((((chosen_2 << 3).wrapping_add(chosen.wrapping_mul(0x28).wrapping_add(platform::rel(0x807C_B7D8u32)))).wrapping_add(4)) as usize);
    let field_0 = read_f32(((chosen_2 << 3).wrapping_add(chosen.wrapping_mul(0x28).wrapping_add(platform::rel(0x807C_B7D8u32)))) as usize);
    let global = read_f32(platform::rel(0x807C_B7ACusize));
    write_f32(this + 0xE8, field_0);
    write_f32(this + 0xEC, field_4_2);
    write_f32(this + 0xF0, global);
    write_f32(this + 0xF4, field_0);
    write_f32(this + 0xF8, field_4_2);
    write_f32(this + 0xFC, global);
    field_0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806D8B80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806d8b80() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806D8E60` (`d_basesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_806d8e60() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_B620usize));
    let global_2 = read_u32(platform::rel(0x807F_B624usize));
    let global_3 = read_u32(platform::rel(0x807F_B628usize));
    let global_4 = read_u32(platform::rel(0x807F_B62Cusize));
    let global_5 = read_u32(platform::rel(0x807F_B630usize));
    let global_6 = read_u32(platform::rel(0x807F_B634usize));
    let global_7 = read_u32(platform::rel(0x807F_B638usize));
    let global_8 = read_u32(platform::rel(0x807F_B63Cusize));
    let global_9 = read_u32(platform::rel(0x807F_B640usize));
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
    method_call(platform::rel(0x8082_D928u32), platform::rel(0x807F_B68Cu32), platform::rel(0x807F_B638u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_D928usize), platform::rel(0x807F_B6F0u32));
    write_u32(platform::rel(0x8082_D934usize), local_68);
    write_u32(platform::rel(0x8082_D938usize), local_6c);
    write_u32(platform::rel(0x8082_D93Cusize), local_70);
    write_u32(platform::rel(0x8082_D940usize), local_5c);
    write_u32(platform::rel(0x8082_D944usize), local_60);
    write_u32(platform::rel(0x8082_D948usize), local_64);
    write_u32(platform::rel(0x8082_D94Cusize), local_50);
    write_u32(platform::rel(0x8082_D950usize), local_54);
    write_u32(platform::rel(0x8082_D954usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_D928u32), platform::rel(0x806D_90E0u32), platform::rel(0x8082_D918u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x807F_B644usize));
    let global_11 = read_u32(platform::rel(0x807F_B648usize));
    let global_12 = read_u32(platform::rel(0x807F_B64Cusize));
    let global_13 = read_u32(platform::rel(0x807F_B650usize));
    let global_14 = read_u32(platform::rel(0x807F_B654usize));
    let global_15 = read_u32(platform::rel(0x807F_B658usize));
    let global_16 = read_u32(platform::rel(0x807F_B65Cusize));
    let global_17 = read_u32(platform::rel(0x807F_B660usize));
    let global_18 = read_u32(platform::rel(0x807F_B664usize));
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
    method_call(platform::rel(0x8082_D968u32), platform::rel(0x807F_B6B0u32), platform::rel(0x807F_B65Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_D968usize), platform::rel(0x807F_B6F0u32));
    write_u32(platform::rel(0x8082_D974usize), local_44);
    write_u32(platform::rel(0x8082_D978usize), local_48);
    write_u32(platform::rel(0x8082_D97Cusize), local_4c);
    write_u32(platform::rel(0x8082_D980usize), local_38);
    write_u32(platform::rel(0x8082_D984usize), local_3c);
    write_u32(platform::rel(0x8082_D988usize), local_40);
    write_u32(platform::rel(0x8082_D98Cusize), local_2c);
    write_u32(platform::rel(0x8082_D990usize), local_30);
    write_u32(platform::rel(0x8082_D994usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_D968u32), platform::rel(0x806D_90E0u32), platform::rel(0x8082_D958u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x807F_B668usize));
    let global_20 = read_u32(platform::rel(0x807F_B66Cusize));
    let global_21 = read_u32(platform::rel(0x807F_B670usize));
    let global_22 = read_u32(platform::rel(0x807F_B674usize));
    let global_23 = read_u32(platform::rel(0x807F_B678usize));
    let global_24 = read_u32(platform::rel(0x807F_B67Cusize));
    let global_25 = read_u32(platform::rel(0x807F_B680usize));
    let global_26 = read_u32(platform::rel(0x807F_B684usize));
    let global_27 = read_u32(platform::rel(0x807F_B688usize));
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
    method_call(platform::rel(0x8082_D9A8u32), platform::rel(0x807F_B6D0u32), platform::rel(0x807F_B680u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_D9A8usize), platform::rel(0x807F_B6F0u32));
    write_u32(platform::rel(0x8082_D9B4usize), local_20);
    write_u32(platform::rel(0x8082_D9B8usize), local_24);
    write_u32(platform::rel(0x8082_D9BCusize), local_28);
    write_u32(platform::rel(0x8082_D9C0usize), local_14);
    write_u32(platform::rel(0x8082_D9C4usize), local_18);
    write_u32(platform::rel(0x8082_D9C8usize), local_1c);
    write_u32(platform::rel(0x8082_D9CCusize), global_19);
    write_u32(platform::rel(0x8082_D9D0usize), local_c);
    write_u32(platform::rel(0x8082_D9D4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8082_D9A8u32), platform::rel(0x806D_90E0u32), platform::rel(0x8082_D998u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806D9140` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806d9140(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806D91D0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806d91d0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806D9340` (`d_basesNP`), 604 bytes.
pub unsafe fn step_through_806d96a0_806d9340(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    call1(platform::rel(0x806D_96A0usize), this as u32);
    let field_4 = read_u32(this + 4);
    let global = read_f32(platform::rel(0x807C_B87Cusize));
    write_u32(stack + 4, (field_4 >> 8) & 0xF);
    let global_2 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_B8A8usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_B8A8usize) + 4)));
    write_u32(stack, 0x4330_0000);
    let global_3 = read_f32(platform::rel(0x807C_B880usize));
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    let global_4 = read_f32(platform::rel(0x807C_B884usize));
    let global_5 = read_f32(platform::rel(0x807C_B888usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_u16(this + 0x5B8, (((field_4 >> 12) & 0xF).wrapping_add(3)) as u16);
    let chosen: f32;
    if (fadds(f64::from((f64::from(global_3) * f64::from(fsubs(local_8, global_2))) as f32), f64::from(global_4))) < global_5 {
        chosen = global_5;
    } else {
        chosen = fadds(f64::from((f64::from(global_3) * f64::from(fsubs(local_8, global_2))) as f32), f64::from(global_4));
    }
    write_u32(stack + 0xC, (field_4 >> 4) & 0xF);
    let global_6 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_B8A8usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_B8A8usize) + 4)));
    write_u32(stack + 8, 0x4330_0000);
    let global_7 = read_f32(platform::rel(0x807C_B880usize));
    let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    let global_8 = read_f32(platform::rel(0x807C_B884usize));
    let global_9 = read_f32(platform::rel(0x807C_B888usize));
    let chosen_2: f32;
    if (fadds(f64::from((f64::from(global_7) * f64::from(fsubs(local_10, global_6))) as f32), f64::from(global_8))) < global_9 {
        chosen_2 = global_9;
    } else {
        chosen_2 = fadds(f64::from((f64::from(global_7) * f64::from(fsubs(local_10, global_6))) as f32), f64::from(global_8));
    }
    write_u32(stack + 0x14, field_4.rotate_left(4) & 0xF0);
    let global_10 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_B8A8usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_B8A8usize) + 4)));
    write_u32(stack + 0x10, 0x4330_0000);
    let local_18 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    write_f32(this + 0x5A0, chosen);
    write_f32(this + 0x5A8, fadds(f64::from(chosen), f64::from(chosen_2)));
    write_f32(this + 0x5A4, fsubs(local_18, global_10));
    write_u32(this + 0x5B4, (field_4 >> 28) & 1);
    if (field_4 >> 28) & 1 != 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x18) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32, f32, f32, f32) -> u32);
        method_call((this + 0x394) as u32, platform::rel(0x8082_D9E8u32), global_10 as f32, fadds(f64::from(chosen), f64::from(chosen_2)), fsubs(local_10, global_6), global, chosen);
    } else {
        write_f32(this + 0x5AC, chosen);
        let method_call = platform::guest_fn!(platform::rel(0x806D_9E80usize), fn(u32, u32, f32, f32, f32, f32, f32) -> u32);
        method_call(this as u32, field_4, global_10 as f32, fadds(f64::from(chosen), f64::from(chosen_2)), fsubs(local_10, global_6), global, chosen);
        call1(platform::rel(0x806D_9FC0usize), this as u32);
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394_2 + 0x18) as usize;
        call2(method_2, (this + 0x394) as u32, platform::rel(0x8082_DA28u32));
    }
    let field_5a4 = read_f32(this + 0x5A4);
    let global_11 = read_f32(platform::rel(0x807C_B890usize));
    let field_5ac = read_f32(this + 0x5AC);
    let field_5a8 = read_f32(this + 0x5A8);
    let global_12 = read_f32(platform::rel(0x807C_B894usize));
    let global_13 = read_f32(platform::rel(0x807C_B88Cusize));
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let global_14 = read_f32(platform::rel(0x807C_B89Cusize));
    let global_15 = read_f32(platform::rel(0x807C_B898usize));
    let global_16 = read_f32(platform::rel(0x807C_B87Cusize));
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x560, global_16);
    write_f32(this + 0x564, global_16);
    write_f32(this + 0x568, global_16);
    write_f32(this + 0x56C, global_16);
    write_f32(this + 0x570, global_16);
    write_f32(this + 0x574, global_16);
    write_f32(this + 0x57C, global_16);
    write_f32(this + 0x580, global_16);
    write_f32(this + 0x578, (f64::from(global_13) * f64::from((f64::from(fsubs(f64::from(field_5a4), f64::from(global_11))) * f64::from(global_12)) as f32)) as f32);
    write_f32(this + 0x53C, fsubs(f64::from(fadds(f64::from(global_14), f64::from(field_ac))), f64::from(global_14)));
    write_f32(this + 0x540, fadds(f64::from((f64::from(global_13) * f64::from(field_5ac)) as f32), f64::from(fadds(f64::from(global_11), f64::from(field_b0)))));
    write_f32(this + 0x544, fsubs(f64::from(field_b4), f64::from(global_15)));
    write_f32(this + 0x548, fadds(f64::from(field_ac), f64::from(field_5a4)));
    write_f32(this + 0x54C, fadds(f64::from(fadds(f64::from(global_11), f64::from(field_b0))), f64::from((f64::from(global_13) * f64::from(fadds(f64::from(field_5a8), f64::from(field_5ac)))) as f32)));
    write_f32(this + 0x550, fsubs(f64::from(field_b4), f64::from(global_15)));
    write_f32(this + 0x554, fadds(f64::from(field_ac), f64::from((f64::from(global_13) * f64::from(field_5a4)) as f32)));
    write_f32(this + 0x558, fadds(f64::from(global_15), f64::from(field_b0)));
    write_f32(this + 0x55C, fsubs(f64::from(field_b4), f64::from(global_15)));
    let method_call = platform::guest_fn!(platform::rel(0x806D_9810usize), fn(u32, f32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, fadds(f64::from(field_ac), f64::from(field_5a4)), fsubs(f64::from(fadds(f64::from(global_14), f64::from(field_ac))), f64::from(global_14)), field_ac, fadds(f64::from(fadds(f64::from(global_11), f64::from(field_b0))), f64::from((f64::from(global_13) * f64::from(fadds(f64::from(field_5a8), f64::from(field_5ac)))) as f32)), fadds(f64::from(global_15), f64::from(field_b0)), field_b0, fadds(f64::from((f64::from(global_13) * f64::from(field_5ac)) as f32), f64::from(fadds(f64::from(global_11), f64::from(field_b0)))), global_15);
    call1(platform::rel(0x806D_9990usize), this as u32);
    let global_17 = read_f32(platform::rel(0x807C_B888usize));
    let global_18 = read_f32(platform::rel(0x807C_B8A0usize));
    let global_19 = read_f32(0x8042_BB0C);
    write_f32(this + 0x320, global_17);
    write_f32(this + 0x324, global_17);
    write_f32(this + 0x338, fadds(f64::from(global_18), f64::from(global_19)));
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806D95A0` (`d_basesNP`), 148 bytes.
pub unsafe fn step_through_80064f50_806d95a0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8006_4F50, this as u32, 0);
    if result == 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x10) as usize;
        call1(method, (this + 0x394) as u32);
        let field_5b0 = read_f32(this + 0x5B0);
        let global = read_f32(platform::rel(0x807C_B8B0usize));
        let field_5ba = read_u16(this + 0x5BA) as i16 as u32;
        write_u32(stack + 4, fctiwz((f64::from(global) * f64::from(field_5b0)) as f32));
        let local_c = read_u32(stack + 4);
        write_u16(this + 0x5BA, (field_5ba.wrapping_add(local_c as i16 as u32)) as u16);
        let method_call = platform::guest_fn!(platform::rel(0x806D_9810usize), fn(u32, u32, f32) -> u32);
        method_call(this as u32, field_5ba, global);
        call1(platform::rel(0x806D_9990usize), this as u32);
    }
    1
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806D9640` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_0_806d9640(arg3: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg3 as usize, Descriptor::new(arg3.wrapping_add(0x584) as usize));
    call1(member, receiver as u32);
    1
}

/// Calls `0x806D9F70`.
///
/// # Original (untabled)
/// - Address: `0x806D9670` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_806d9f70_806d9670(arg3: u32) -> u32 {
    call1(platform::rel(0x806D_9F70usize), arg3);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806D9BE0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806d9be0() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806DA110` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_806da110(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Stores 3 fields, starting at `+0x588`.
///
/// # Original (untabled)
/// - Address: `0x806DA1F0` (`d_basesNP`), 32 bytes.
pub unsafe fn copy_into_588_806da1f0(this: usize) {
    let global = read_u32(platform::rel(0x807F_B794usize));
    let global_2 = read_u32(platform::rel(0x807F_B798usize));
    write_u32(this + 0x588, global_2);
    write_u32(this + 0x584, global);
    let global_3 = read_u32(platform::rel(0x807F_B79Cusize));
    write_u32(this + 0x58C, global_3);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806DA210` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806da210() {
}

/// Stores 4 fields, starting at `+0x5B0`.
///
/// # Original (untabled)
/// - Address: `0x806DA2A0` (`d_basesNP`), 44 bytes.
pub unsafe fn copy_into_5b0_806da2a0(this: usize) {
    let global = read_f32(platform::rel(0x807C_B888usize));
    write_f32(this + 0x5B0, global);
    let global_2 = read_u32(platform::rel(0x807F_B7A0usize));
    let global_3 = read_u32(platform::rel(0x807F_B7A4usize));
    write_u32(this + 0x588, global_3);
    write_u32(this + 0x584, global_2);
    let global_4 = read_u32(platform::rel(0x807F_B7A8usize));
    write_u32(this + 0x58C, global_4);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806DA2D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806da2d0() {
}

/// Writes fixed values, starting at `+0x5BC`.
///
/// # Original (untabled)
/// - Address: `0x806DA3F0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_5bc_806da3f0(this: usize) {
    write_u8(this + 0x5BC, 4);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806DA400` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806da400() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806DA500` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806da500() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806DA510` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806da510() {
}

/// Calls `0x800E20A0`.
///
/// # Original (untabled)
/// - Address: `0x806DA860` (`d_basesNP`), 44 bytes.
pub unsafe fn call_800e20a0_806da860(this: usize) -> u32 {
    let field_5bd = u32::from(read_u8(this + 0x5BD));
    if ((field_5bd as i8 as u32) as i32) < 0 {
        return this as u32;
    }
    let field_530 = read_f32(this + 0x530);
    let global = read_u32(0x8042_A050);
    let field_534 = read_f32(this + 0x534);
    let method_call = platform::guest_fn!(0x800E_20A0, fn(u32, u32, u32, u32, f32, f32) -> u32);
    let result = method_call(global, this as u32, 4, field_5bd as i8 as u32, field_530, field_534);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806DA950` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806da950() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806DA960` (`d_basesNP`), 80 bytes.
pub unsafe fn call_slot_18_806da960(this: usize) -> u32 {
    let field_5b4 = read_u32(this + 0x5B4);
    if field_5b4 == 0 {
        return this as u32;
    }
    let field_358 = read_u32(this + 0x358);
    let pointer = read_u32(0x8042_A078) as usize;
    let field_35c = read_u32(this + 0x35C);
    let field_0 = read_u32(pointer);
    let field_4 = read_u32(pointer + 4);
    if (field_4 & field_35c) | (field_0 & field_358) != 0 {
        return this as u32;
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call4(method, (this + 0x394) as u32, platform::rel(0x8082_D9E8u32), field_0, field_4);
    result
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806DAA80` (`d_basesNP`), 1200 bytes.
pub unsafe fn step_through_8015f7c0_806daa80() -> u32 {
    // The original's frame of 0x100 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 62]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_B890usize));
    let global_2 = read_u32(platform::rel(0x807F_B894usize));
    let global_3 = read_u32(platform::rel(0x807F_B898usize));
    let global_4 = read_u32(platform::rel(0x807F_B89Cusize));
    let global_5 = read_u32(platform::rel(0x807F_B8A0usize));
    let global_6 = read_u32(platform::rel(0x807F_B8A4usize));
    let global_7 = read_u32(platform::rel(0x807F_B8A8usize));
    let global_8 = read_u32(platform::rel(0x807F_B8ACusize));
    let global_9 = read_u32(platform::rel(0x807F_B8B0usize));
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
    method_call(platform::rel(0x8082_D9E8u32), platform::rel(0x807F_B968u32), platform::rel(0x807F_B8A8u32), global_8, global_7, global_6, global_5, global_4);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x8082_D9E8usize), platform::rel(0x807F_BA38u32));
    write_u32(platform::rel(0x8082_D9F4usize), local_d4);
    write_u32(platform::rel(0x8082_D9F8usize), local_d8);
    write_u32(platform::rel(0x8082_D9FCusize), local_dc);
    write_u32(platform::rel(0x8082_DA00usize), local_c8);
    write_u32(platform::rel(0x8082_DA04usize), local_cc);
    write_u32(platform::rel(0x8082_DA08usize), local_d0);
    write_u32(platform::rel(0x8082_DA0Cusize), local_bc);
    write_u32(platform::rel(0x8082_DA10usize), local_c0);
    write_u32(platform::rel(0x8082_DA14usize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_D9E8u32), platform::rel(0x806D_AF30u32), platform::rel(0x8082_D9D8u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_10 = read_u32(platform::rel(0x807F_B8B4usize));
    let global_11 = read_u32(platform::rel(0x807F_B8B8usize));
    let global_12 = read_u32(platform::rel(0x807F_B8BCusize));
    let global_13 = read_u32(platform::rel(0x807F_B8C0usize));
    let global_14 = read_u32(platform::rel(0x807F_B8C4usize));
    let global_15 = read_u32(platform::rel(0x807F_B8C8usize));
    let global_16 = read_u32(platform::rel(0x807F_B8CCusize));
    let global_17 = read_u32(platform::rel(0x807F_B8D0usize));
    let global_18 = read_u32(platform::rel(0x807F_B8D4usize));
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
    method_call(platform::rel(0x8082_DA28u32), platform::rel(0x807F_B988u32), platform::rel(0x807F_B8CCu32), global_17, global_16, global_15, global_14, global_13);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x8082_DA28usize), platform::rel(0x807F_BA38u32));
    write_u32(platform::rel(0x8082_DA34usize), local_b0);
    write_u32(platform::rel(0x8082_DA38usize), local_b4);
    write_u32(platform::rel(0x8082_DA3Cusize), local_b8);
    write_u32(platform::rel(0x8082_DA40usize), local_a4);
    write_u32(platform::rel(0x8082_DA44usize), local_a8);
    write_u32(platform::rel(0x8082_DA48usize), local_ac);
    write_u32(platform::rel(0x8082_DA4Cusize), local_98);
    write_u32(platform::rel(0x8082_DA50usize), local_9c);
    write_u32(platform::rel(0x8082_DA54usize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_DA28u32), platform::rel(0x806D_AF30u32), platform::rel(0x8082_DA18u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_19 = read_u32(platform::rel(0x807F_B8D8usize));
    let global_20 = read_u32(platform::rel(0x807F_B8DCusize));
    let global_21 = read_u32(platform::rel(0x807F_B8E0usize));
    let global_22 = read_u32(platform::rel(0x807F_B8E4usize));
    let global_23 = read_u32(platform::rel(0x807F_B8E8usize));
    let global_24 = read_u32(platform::rel(0x807F_B8ECusize));
    let global_25 = read_u32(platform::rel(0x807F_B8F0usize));
    let global_26 = read_u32(platform::rel(0x807F_B8F4usize));
    let global_27 = read_u32(platform::rel(0x807F_B8F8usize));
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
    method_call(platform::rel(0x8082_DA68u32), platform::rel(0x807F_B9ACu32), platform::rel(0x807F_B8F0u32), global_26, global_25, global_24, global_23, global_22);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_DA68usize), platform::rel(0x807F_BA38u32));
    write_u32(platform::rel(0x8082_DA74usize), local_8c);
    write_u32(platform::rel(0x8082_DA78usize), local_90);
    write_u32(platform::rel(0x8082_DA7Cusize), local_94);
    write_u32(platform::rel(0x8082_DA80usize), local_80);
    write_u32(platform::rel(0x8082_DA84usize), local_84);
    write_u32(platform::rel(0x8082_DA88usize), local_88);
    write_u32(platform::rel(0x8082_DA8Cusize), local_74);
    write_u32(platform::rel(0x8082_DA90usize), local_78);
    write_u32(platform::rel(0x8082_DA94usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_DA68u32), platform::rel(0x806D_AF30u32), platform::rel(0x8082_DA58u32), local_78, local_74, local_88, local_84, local_80);
    let global_28 = read_u32(platform::rel(0x807F_B8FCusize));
    let global_29 = read_u32(platform::rel(0x807F_B900usize));
    let global_30 = read_u32(platform::rel(0x807F_B904usize));
    let global_31 = read_u32(platform::rel(0x807F_B908usize));
    let global_32 = read_u32(platform::rel(0x807F_B90Cusize));
    let global_33 = read_u32(platform::rel(0x807F_B910usize));
    let global_34 = read_u32(platform::rel(0x807F_B914usize));
    let global_35 = read_u32(platform::rel(0x807F_B918usize));
    let global_36 = read_u32(platform::rel(0x807F_B91Cusize));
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
    method_call(platform::rel(0x8082_DAA8u32), platform::rel(0x807F_B9D4u32), platform::rel(0x807F_B914u32), global_35, global_34, global_33, global_32, global_31);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_DAA8usize), platform::rel(0x807F_BA38u32));
    write_u32(platform::rel(0x8082_DAB4usize), local_68);
    write_u32(platform::rel(0x8082_DAB8usize), local_6c);
    write_u32(platform::rel(0x8082_DABCusize), local_70);
    write_u32(platform::rel(0x8082_DAC0usize), local_5c);
    write_u32(platform::rel(0x8082_DAC4usize), local_60);
    write_u32(platform::rel(0x8082_DAC8usize), local_64);
    write_u32(platform::rel(0x8082_DACCusize), local_50);
    write_u32(platform::rel(0x8082_DAD0usize), local_54);
    write_u32(platform::rel(0x8082_DAD4usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_DAA8u32), platform::rel(0x806D_AF30u32), platform::rel(0x8082_DA98u32), local_54, local_50, local_64, local_60, local_5c);
    let global_37 = read_u32(platform::rel(0x807F_B920usize));
    let global_38 = read_u32(platform::rel(0x807F_B924usize));
    let global_39 = read_u32(platform::rel(0x807F_B928usize));
    let global_40 = read_u32(platform::rel(0x807F_B92Cusize));
    let global_41 = read_u32(platform::rel(0x807F_B930usize));
    let global_42 = read_u32(platform::rel(0x807F_B934usize));
    let global_43 = read_u32(platform::rel(0x807F_B938usize));
    let global_44 = read_u32(platform::rel(0x807F_B93Cusize));
    let global_45 = read_u32(platform::rel(0x807F_B940usize));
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
    method_call(platform::rel(0x8082_DAE8u32), platform::rel(0x807F_B9F8u32), platform::rel(0x807F_B938u32), global_44, global_43, global_42, global_41, global_40);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_DAE8usize), platform::rel(0x807F_BA38u32));
    write_u32(platform::rel(0x8082_DAF4usize), local_44);
    write_u32(platform::rel(0x8082_DAF8usize), local_48);
    write_u32(platform::rel(0x8082_DAFCusize), local_4c);
    write_u32(platform::rel(0x8082_DB00usize), local_38);
    write_u32(platform::rel(0x8082_DB04usize), local_3c);
    write_u32(platform::rel(0x8082_DB08usize), local_40);
    write_u32(platform::rel(0x8082_DB0Cusize), local_2c);
    write_u32(platform::rel(0x8082_DB10usize), local_30);
    write_u32(platform::rel(0x8082_DB14usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_DAE8u32), platform::rel(0x806D_AF30u32), platform::rel(0x8082_DAD8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_46 = read_u32(platform::rel(0x807F_B944usize));
    let global_47 = read_u32(platform::rel(0x807F_B948usize));
    let global_48 = read_u32(platform::rel(0x807F_B94Cusize));
    let global_49 = read_u32(platform::rel(0x807F_B950usize));
    let global_50 = read_u32(platform::rel(0x807F_B954usize));
    let global_51 = read_u32(platform::rel(0x807F_B958usize));
    let global_52 = read_u32(platform::rel(0x807F_B95Cusize));
    let global_53 = read_u32(platform::rel(0x807F_B960usize));
    let global_54 = read_u32(platform::rel(0x807F_B964usize));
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
    method_call(platform::rel(0x8082_DB28u32), platform::rel(0x807F_BA18u32), platform::rel(0x807F_B95Cu32), global_53, global_52, global_51, global_50, global_49);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_DB28usize), platform::rel(0x807F_BA38u32));
    write_u32(platform::rel(0x8082_DB34usize), local_20);
    write_u32(platform::rel(0x8082_DB38usize), local_24);
    write_u32(platform::rel(0x8082_DB3Cusize), local_28);
    write_u32(platform::rel(0x8082_DB40usize), local_14);
    write_u32(platform::rel(0x8082_DB44usize), local_18);
    write_u32(platform::rel(0x8082_DB48usize), local_1c);
    write_u32(platform::rel(0x8082_DB4Cusize), global_46);
    write_u32(platform::rel(0x8082_DB50usize), local_c);
    write_u32(platform::rel(0x8082_DB54usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_12 = method_call(platform::rel(0x8082_DB28u32), platform::rel(0x806D_AF30u32), platform::rel(0x8082_DB18u32), local_c, global_46, local_1c, local_18, local_14);
    result_12
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806DAF90` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806daf90(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806DB020` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806db020(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806DB1F0` (`d_basesNP`), 100 bytes.
pub unsafe fn destroy_806db1f0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            if arg3.wrapping_add(0x18) != 0 {
                call2(0x8015_F9F0, arg3.wrapping_add(0x18), 0);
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
/// - Address: `0x806DB260` (`d_basesNP`), 96 bytes.
pub unsafe fn destroy_806db260(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x18) != 0 {
            call2(0x8015_F9F0, arg3.wrapping_add(0x18), 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806DB580` (`d_basesNP`), 196 bytes.
pub unsafe fn step_through_800df890_806db580(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let object_58c = read_u32(this + 0x58C) as usize;
    let method = read_u32(object_58c + 0x10) as usize;
    call1(method, (this + 0x58C) as u32);
    let object_5c8 = read_u32(this + 0x5C8) as usize;
    let method_2 = read_u32(object_5c8 + 0x10) as usize;
    call1(method_2, (this + 0x5C8) as u32);
    let result_3 = call1(0x800D_F890, (this + 0x4C8) as u32);
    let result_4 = call1(0x800D_F890, (this + 0x4DC) as u32);
    write_u16(this + 0x104, result_4 as u16);
    let field_b4 = read_f32(this + 0xB4);
    write_u16(this + 0x4B0, result_3 as u16);
    let field_b0 = read_f32(this + 0xB0);
    write_u16(this + 0x4B2, 0);
    let field_ac = read_f32(this + 0xAC);
    write_u16(this + 0x4B4, result_4 as u16);
    write_f32(stack + 8, field_ac);
    write_u16(stack + 4, result_4 as u16);
    write_f32(stack + 0xC, field_b0);
    write_f32(stack + 0x10, field_b4);
    let field_570 = read_f32(this + 0x570);
    write_u16(stack, result_3 as u16);
    write_u16(stack + 2, 0);
    write_f32(stack + 8, fadds(f64::from(field_ac), f64::from(field_570)));
    let field_574 = read_f32(this + 0x574);
    let method_call = platform::guest_fn!(0x800C_0750, fn(u32, u32, f32, f32) -> u32);
    method_call((this + 0x394) as u32, (stack + 8) as u32, field_574, field_ac);
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x806DB650` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_806db650(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x800C07B0`.
///
/// # Original (untabled)
/// - Address: `0x806DB660` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_800c07b0_806db660(arg3: u32) -> u32 {
    call1(0x800C_07B0, arg3.wrapping_add(0x394));
    1
}

/// Calls `0x800DAED0`.
///
/// # Original (untabled)
/// - Address: `0x806DB690` (`d_basesNP`), 80 bytes.
pub unsafe fn call_800daed0_806db690(this: usize) -> u32 {
    let field_58a = u32::from(read_u8(this + 0x58A));
    let chosen: u32;
    if field_58a != 0 {
        call1(0x800D_AED0, (this + 0x4F0) as u32);
        write_u8(this + 0x58A, 0);
        chosen = 0;
    } else {
        chosen = 1;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806DBA60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806dba60() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806DBA70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806dba70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806DBA80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806dba80() {
}

/// Stores 7 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x806DBA90` (`d_basesNP`), 52 bytes.
pub unsafe fn copy_into_e8_806dba90(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x807C_B8E8usize));
    let global_2 = read_f32(platform::rel(0x807C_B910usize));
    let global_3 = read_f32(platform::rel(0x807C_B914usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_f32(this + 0xF4, global);
    write_f32(this + 0xF8, global_2);
    write_f32(this + 0xFC, global);
    write_f32(this + 0x114, global_3);
    global_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806DBAD0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806dbad0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806DBB60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806dbb60() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806DBB70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806dbb70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806DBBC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806dbbc0() {
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806DBC20` (`d_basesNP`), 216 bytes.
pub unsafe fn step_through_8015f9f0_806dbc20(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x5C8) != 0 {
            if arg3.wrapping_add(0x5C8) != 0 {
                if arg3.wrapping_add(0x5E0) != 0 {
                    call2(0x8015_F9F0, arg3.wrapping_add(0x5E0), 0);
                }
            }
        }
        if arg3.wrapping_add(0x58C) != 0 {
            if arg3.wrapping_add(0x58C) != 0 {
                if arg3.wrapping_add(0x5A4) != 0 {
                    call2(0x8015_F9F0, arg3.wrapping_add(0x5A4), 0);
                }
            }
        }
        if arg3.wrapping_add(0x4F0) != 0 {
            call2(0x800D_AE00, arg3.wrapping_add(0x4F0), 0);
        }
        if arg3.wrapping_add(0x394) != 0 {
            call4(0x802D_CA98, arg3.wrapping_add(0x3B4), 0x8016_9D20, 0x40, 3);
            call2(0x8006_9060, arg3.wrapping_add(0x394), 0xFFFF_FFFF);
        }
        call2(0x8006_42B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x806DBD00` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_806dbd00(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x806DBD60` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_806dbd60(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x806DBD70` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_806dbd70(this: usize) -> u32 {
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
/// - Address: `0x806DBD90` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_806dbd90(this: usize) -> u32 {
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
/// - Address: `0x806DBDB0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_806dbdb0(this: usize) -> u32 {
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
/// - Address: `0x806DBDD0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_806dbdd0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x806DBDE0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_806dbde0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x806DBDF0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_806dbdf0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x806DBE00` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_806dbe00(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x806DBE10` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_806dbe10(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x806DBE20` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_806dbe20(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x806DBE30` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_806dbe30(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806DBE40` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806dbe40(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806DC270` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806dc270(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806DC300` (`d_basesNP`), 108 bytes.
pub unsafe fn create_806dc300() -> u32 {
    let result = call1(0x8016_28C0, 0x4A8);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807F_BE00u32));
        call2(0x8006_9020, result.wrapping_add(0x3D0), platform::rel(0x807F_BE00u32));
        write_u32(result.wrapping_add(0x3EC) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x3F0));
        call1(0x800D_B130, result.wrapping_add(0x430));
    }
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806DC370` (`d_basesNP`), 364 bytes.
pub unsafe fn step_through_806dc5b0_806dc370(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(platform::rel(0x806D_C5B0usize), this as u32);
    let field_4 = read_u32(this + 4);
    let global = read_f32(platform::rel(0x807C_B950usize));
    let field_7f8346c8 = read_u32(((field_4.rotate_left(30) & 0x3C).wrapping_add(platform::rel(0x807C_B938u32))) as usize);
    write_u32(this + 0x4A0, field_7f8346c8);
    let chosen: f32;
    if field_4 & 0xF != 0 {
        write_u32(stack + 4, field_4 & 0xF);
        let global_2 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_B978usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_B978usize) + 4)));
        write_u32(stack, 0x4330_0000);
        let global_3 = read_f32(platform::rel(0x807C_B954usize));
        let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
        chosen = (f64::from(global_3) * f64::from(fsubs(local_8, global_2))) as f32;
    } else {
        chosen = global;
    }
    let global_4 = read_f32(platform::rel(0x807C_B950usize));
    let global_5 = read_f32(platform::rel(0x807C_B958usize));
    let global_6 = read_f32(platform::rel(0x807C_B95Cusize));
    let global_7 = read_f32(platform::rel(0x807C_B960usize));
    let global_8 = read_f32(platform::rel(0x807C_B964usize));
    write_f32(this + 0xDC, (f64::from(global_5) * f64::from(chosen)) as f32);
    let global_9 = read_f32(platform::rel(0x807C_B968usize));
    write_f32(this + 0xE0, global_5);
    write_f32(this + 0xE4, global_6);
    write_u16(this + 0x104, 0);
    let global_10 = u32::from(read_u8(0x8042_9D28));
    write_u8(this + 0x47A, global_10 as u8);
    let method_call = platform::guest_fn!(0x800D_B180, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x430) as u32, this as u32, 0, 1, 0, global_8, global_8, global_9, fadds(f64::from(global_7), f64::from((f64::from(global_5) * f64::from((f64::from(global_4) * f64::from(chosen)) as f32)) as f32)), -(fadds(f64::from(global_7), f64::from((f64::from(global_5) * f64::from((f64::from(global_4) * f64::from(chosen)) as f32)) as f32))), global_5);
    write_u8(this + 0x472, 1);
    write_u32(this + 0x49C, (field_4 >> 28) & 1);
    if (field_4 >> 28) & 1 != 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x18) as usize;
        call2(method, (this + 0x394) as u32, platform::rel(0x8082_DC68u32));
    } else {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394_2 + 0x18) as usize;
        call2(method_2, (this + 0x394) as u32, platform::rel(0x8082_DCA8u32));
    }
    let global_11 = read_f32(platform::rel(0x807C_B964usize));
    let global_12 = read_f32(platform::rel(0x807C_B96Cusize));
    let global_13 = read_f32(0x8042_BB08);
    let global_14 = read_f32(platform::rel(0x807C_B970usize));
    write_f32(this + 0x320, global_11);
    write_f32(this + 0x324, global_11);
    write_f32(this + 0x340, fadds(f64::from(global_12), f64::from(global_13)));
    write_f32(this + 0x344, fadds(f64::from(global_14), f64::from(global_13)));
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806DC4E0` (`d_basesNP`), 104 bytes.
pub unsafe fn step_through_80064f50_806dc4e0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394 + 0x10) as usize;
    call1(method_2, (this + 0x394) as u32);
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    write_u16(this + 0x470, field_104 as u16);
    let object_430 = read_u32(this + 0x430) as usize;
    let method = read_u32(object_430 + 0xC) as usize;
    call1(method, (this + 0x430) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806DC550` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_0_806dc550(arg3: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg3 as usize, Descriptor::new(arg3.wrapping_add(0x490) as usize));
    call1(member, receiver as u32);
    1
}

/// Calls `0x800DAED0`.
///
/// # Original (untabled)
/// - Address: `0x806DC580` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_800daed0_806dc580(arg3: u32) -> u32 {
    call1(0x800D_AED0, arg3.wrapping_add(0x430));
    1
}

/// Calls `0x800DAED0`.
///
/// # Original (untabled)
/// - Address: `0x806DC750` (`d_basesNP`), 36 bytes.
pub unsafe fn call_800daed0_806dc750(this: usize) -> u32 {
    let global = read_u32(platform::rel(0x807F_BDE4usize));
    let global_2 = read_u32(platform::rel(0x807F_BDE8usize));
    write_u32(this + 0x494, global_2);
    write_u32(this + 0x490, global);
    let global_3 = read_u32(platform::rel(0x807F_BDECusize));
    write_u32(this + 0x498, global_3);
    let result = call3(0x800D_AED0, (this + 0x430) as u32, global, platform::rel(0x807F_BDE4u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806DC780` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806dc780() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806DC790` (`d_basesNP`), 68 bytes.
pub unsafe fn call_slot_18_806dc790(this: usize) -> u32 {
    let field_358 = read_u32(this + 0x358);
    let pointer = read_u32(0x8042_A078) as usize;
    let field_35c = read_u32(this + 0x35C);
    let field_0 = read_u32(pointer);
    let field_4 = read_u32(pointer + 4);
    if (field_4 & field_35c) | (field_0 & field_358) == 0 {
        return this as u32;
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call4(method, (this + 0x394) as u32, platform::rel(0x8082_DCA8u32), field_0, field_4);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806DC840` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806dc840() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806DC9D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806dc9d0() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806DCA70` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_800dae00_806dca70(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x430) != 0 {
            call2(0x800D_AE00, arg3.wrapping_add(0x430), 0);
        }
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
/// - Address: `0x806DCB00` (`d_basesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_806dcb00() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_BEE0usize));
    let global_2 = read_u32(platform::rel(0x807F_BEE4usize));
    let global_3 = read_u32(platform::rel(0x807F_BEE8usize));
    let global_4 = read_u32(platform::rel(0x807F_BEECusize));
    let global_5 = read_u32(platform::rel(0x807F_BEF0usize));
    let global_6 = read_u32(platform::rel(0x807F_BEF4usize));
    let global_7 = read_u32(platform::rel(0x807F_BEF8usize));
    let global_8 = read_u32(platform::rel(0x807F_BEFCusize));
    let global_9 = read_u32(platform::rel(0x807F_BF00usize));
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
    method_call(platform::rel(0x8082_DC68u32), platform::rel(0x807F_BF28u32), platform::rel(0x807F_BEF8u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_DC68usize), platform::rel(0x807F_BF68u32));
    write_u32(platform::rel(0x8082_DC74usize), local_44);
    write_u32(platform::rel(0x8082_DC78usize), local_48);
    write_u32(platform::rel(0x8082_DC7Cusize), local_4c);
    write_u32(platform::rel(0x8082_DC80usize), local_38);
    write_u32(platform::rel(0x8082_DC84usize), local_3c);
    write_u32(platform::rel(0x8082_DC88usize), local_40);
    write_u32(platform::rel(0x8082_DC8Cusize), local_2c);
    write_u32(platform::rel(0x8082_DC90usize), local_30);
    write_u32(platform::rel(0x8082_DC94usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_DC68u32), platform::rel(0x806D_CCC0u32), platform::rel(0x8082_DC58u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x807F_BF04usize));
    let global_11 = read_u32(platform::rel(0x807F_BF08usize));
    let global_12 = read_u32(platform::rel(0x807F_BF0Cusize));
    let global_13 = read_u32(platform::rel(0x807F_BF10usize));
    let global_14 = read_u32(platform::rel(0x807F_BF14usize));
    let global_15 = read_u32(platform::rel(0x807F_BF18usize));
    let global_16 = read_u32(platform::rel(0x807F_BF1Cusize));
    let global_17 = read_u32(platform::rel(0x807F_BF20usize));
    let global_18 = read_u32(platform::rel(0x807F_BF24usize));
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
    method_call(platform::rel(0x8082_DCA8u32), platform::rel(0x807F_BF48u32), platform::rel(0x807F_BF1Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_DCA8usize), platform::rel(0x807F_BF68u32));
    write_u32(platform::rel(0x8082_DCB4usize), local_20);
    write_u32(platform::rel(0x8082_DCB8usize), local_24);
    write_u32(platform::rel(0x8082_DCBCusize), local_28);
    write_u32(platform::rel(0x8082_DCC0usize), local_14);
    write_u32(platform::rel(0x8082_DCC4usize), local_18);
    write_u32(platform::rel(0x8082_DCC8usize), local_1c);
    write_u32(platform::rel(0x8082_DCCCusize), global_10);
    write_u32(platform::rel(0x8082_DCD0usize), local_c);
    write_u32(platform::rel(0x8082_DCD4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8082_DCA8u32), platform::rel(0x806D_CCC0u32), platform::rel(0x8082_DC98u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806DCD20` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806dcd20(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806DCDB0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806dcdb0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806DCF10` (`d_basesNP`), 656 bytes.
pub unsafe fn step_through_800db180_806dcf10(this: usize) -> u32 {
    // The original's frame of 0x60 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4 = read_u32(this + 4);
    let global = read_f32(platform::rel(0x807C_B9B0usize));
    write_u32(stack + 0x1C, (field_4 & 0xF).wrapping_add(4));
    let global_2 = read_f32(platform::rel(0x807C_B9B8usize));
    write_u32(stack + 0x18, 0x4330_0000);
    let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_B9D0usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_B9D0usize) + 4)));
    let local_20 = f64::from_bits((u64::from(read_u32(stack + 0x18)) << 32) | u64::from(read_u32(stack + 0x18 + 4)));
    let global_4 = read_f32(platform::rel(0x807C_B9B4usize));
    let field_7f834658 = read_f32(((field_4.rotate_left(26) & 4).wrapping_add(platform::rel(0x807C_B9A8u32))) as usize);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(this + 0x708, field_b0);
    write_f32(this + 0xB0, fsubs(f64::from(field_b0), f64::from((f64::from(fsubs(local_20, global_3)) * f64::from(global_4)) as f32)));
    write_f32(this + 0x70C, field_7f834658);
    write_f32(this + 0x71C, (f64::from(fsubs(local_20, global_3)) * f64::from(global_4)) as f32);
    let method_call = platform::guest_fn!(0x800D_B180, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x5BC) as u32, this as u32, 0, 1, 0, global_2, global_2, (f64::from(fsubs(local_20, global_3)) * f64::from(global_4)) as f32, global_2, global_2, fsubs(f64::from(field_b0), f64::from((f64::from(fsubs(local_20, global_3)) * f64::from(global_4)) as f32)), field_b0, global);
    write_u8(this + 0x603, 0xA);
    write_u32(this + 0x5F8, 0xD80);
    call1(0x800D_AE80, (this + 0x5BC) as u32);
    let global_5 = read_f32(platform::rel(0x807C_B9B8usize));
    let global_6 = read_f32(platform::rel(0x807C_B9BCusize));
    let method_call = platform::guest_fn!(0x800D_B180, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x61C) as u32, this as u32, 0xFFFF_E000, 1, 0, global_5, global_5, global_5, global_6, global_5);
    write_u8(this + 0x663, 0xA);
    write_u32(this + 0x658, 0x900);
    call1(0x800D_AE80, (this + 0x61C) as u32);
    let global_7 = read_f32(platform::rel(0x807C_B9B8usize));
    let global_8 = read_f32(platform::rel(0x807C_B9C0usize));
    let method_call = platform::guest_fn!(0x800D_B180, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x67C) as u32, this as u32, 0x2000, 1, 0, global_7, global_7, global_7, global_7, global_8);
    write_u8(this + 0x6C3, 0xA);
    write_u32(this + 0x6B8, 0x480);
    call1(0x800D_AE80, (this + 0x67C) as u32);
    call1(platform::rel(0x806D_D730usize), this as u32);
    call1(platform::rel(0x806D_DAF0usize), this as u32);
    write_u32(stack, 0x80);
    let method_call = platform::guest_fn!(0x800D_F860, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call((this + 0x5A8) as u32, 0x40, 0x20, 2, 0x800, 0, 0, 8);
    let global_9 = read_f32(platform::rel(0x807C_B9C8usize));
    let field_710 = read_f32(this + 0x710);
    let global_10 = read_f32(platform::rel(0x807C_B9B8usize));
    let global_11 = read_f32(platform::rel(0x807C_B9CCusize));
    let global_12 = read_f32(platform::rel(0x807C_B9C4usize));
    write_f32(stack + 8, global_10);
    write_f32(stack + 0x10, global_10);
    write_f32(stack + 0xC, fsubs(f64::from((f64::from(fsubs(local_20, global_3)) * f64::from(global_4)) as f32), f64::from(global_12)));
    write_u32(stack + 0x24, fctiwz((f64::from(fadds(f64::from(global_9), f64::from(field_710))) * f64::from(global_11)) as f32));
    let local_2c = read_u32(stack + 0x24);
    write_u32(this + 0x5A0, local_2c);
    write_f32(this + 0x56C, global_10);
    write_f32(this + 0x570, fsubs(f64::from((f64::from(fsubs(local_20, global_3)) * f64::from(global_4)) as f32), f64::from(global_12)));
    write_f32(this + 0x574, global_10);
    write_u32(this + 0x5A4, 2);
    write_u16(this + 0x590, 0);
    write_u16(this + 0x592, 0);
    write_u16(this + 0x594, 0);
    let method_call = platform::guest_fn!(0x800C_06C0, fn(u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x474) as u32, 2, local_2c, fsubs(f64::from((f64::from(fsubs(local_20, global_3)) * f64::from(global_4)) as f32), f64::from(global_12)), global_12, global_10);
    let global_13 = read_f32(platform::rel(0x807C_B9C8usize));
    let global_14 = read_f32(platform::rel(0x807C_B9B0usize));
    let field_ac = read_f32(this + 0xAC);
    let field_b0_2 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x6E8, global_14);
    write_f32(this + 0x6EC, global_14);
    write_f32(this + 0x6F0, global_14);
    write_f32(this + 0x6DC, field_ac);
    write_f32(this + 0x6E0, field_b0_2);
    write_f32(this + 0x6E4, field_b4);
    write_f32(this + 0x704, fsubs(f64::from((f64::from(fsubs(local_20, global_3)) * f64::from(global_4)) as f32), f64::from(global_13)));
    let method_call = platform::guest_fn!(platform::rel(0x806D_D650usize), fn(u32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, field_b0_2, field_ac, global_14, fsubs(f64::from((f64::from(fsubs(local_20, global_3)) * f64::from(global_4)) as f32), f64::from(global_13)));
    call1(platform::rel(0x806D_D510usize), this as u32);
    call1(platform::rel(0x806D_D550usize), this as u32);
    let field_710_2 = read_f32(this + 0x710);
    let global_15 = read_f32(platform::rel(0x807C_B9CCusize));
    let global_16 = read_f32(platform::rel(0x807C_B9C8usize));
    write_f32(this + 0x598, (f64::from(field_710_2) * f64::from(global_15)) as f32);
    let method_call = platform::guest_fn!(0x800C_0750, fn(u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x474) as u32, (this + 0xAC) as u32, fadds(f64::from(global_16), f64::from(field_710_2)), field_710_2, (f64::from(field_710_2) * f64::from(global_15)) as f32);
    1
}

/// Runs 19 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806DD2F0` (`d_basesNP`), 460 bytes.
pub unsafe fn step_through_800c07b0_806dd2f0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x800C_07B0, (this + 0x474) as u32);
    let field_6e4 = read_f32(this + 0x6E4);
    let field_6e0 = read_f32(this + 0x6E0);
    let field_6dc = read_f32(this + 0x6DC);
    write_f32(stack + 0x20, field_6dc);
    write_f32(stack + 0x24, field_6e0);
    write_f32(stack + 0x28, field_6e4);
    write_u16(stack + 0x18, 0);
    write_u16(stack + 0x1A, 0);
    write_u16(stack + 0x1C, 0);
    let method_call = platform::guest_fn!(0x8006_4AF0, fn(u32, u32, u32, f32, f32) -> u32);
    method_call((stack + 0x20) as u32, (stack + 0x18) as u32, 1, field_6e0, field_6dc);
    let local_30 = read_f32(stack + 0x28);
    let local_2c = read_f32(stack + 0x24);
    let local_28 = read_f32(stack + 0x20);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, local_28, local_2c, local_30);
    let local_22 = u32::from(read_u16(stack + 0x1A));
    write_u16(stack + 0x14, local_22 as u16);
    call2(0x8016_EDD0, (this + 0x7C) as u32, (stack + 0x14) as u32);
    let local_20 = u32::from(read_u16(stack + 0x18));
    write_u16(stack + 0x10, local_20 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 0x10) as u32);
    let local_24 = u32::from(read_u16(stack + 0x1C));
    write_u16(stack + 0xC, local_24 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, (stack + 0xC) as u32);
    call2(0x8016_A170, (this + 0x3F4) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x3F4) as u32, (this + 0x6E8) as u32);
    call2(0x8016_A1A0, (this + 0x3F4) as u32, 0);
    let object_3f4 = read_u32(this + 0x3F4) as usize;
    let method_2 = read_u32(object_3f4 + 0x14) as usize;
    call1(method_2, (this + 0x3F4) as u32);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack + 0x20, field_ac);
    let global = read_f32(platform::rel(0x807C_B9DCusize));
    let field_b0 = read_f32(this + 0xB0);
    write_f32(stack + 0x24, field_b0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(stack + 0x28, field_b4);
    let field_708 = read_f32(this + 0x708);
    write_u16(stack + 0x18, 0);
    write_f32(stack + 0x24, fsubs(f64::from(field_708), f64::from(global)));
    write_u16(stack + 0x1A, 0);
    write_u16(stack + 0x1C, 0);
    let method_call = platform::guest_fn!(0x8006_4AF0, fn(u32, u32, u32, f32) -> u32);
    method_call((stack + 0x20) as u32, (stack + 0x18) as u32, 1, field_708);
    let local_30_2 = read_f32(stack + 0x28);
    let local_2c_2 = read_f32(stack + 0x24);
    let local_28_2 = read_f32(stack + 0x20);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, local_28_2, local_2c_2, local_30_2);
    let local_22_2 = u32::from(read_u16(stack + 0x1A));
    write_u16(stack + 8, local_22_2 as u16);
    call2(0x8016_EDD0, (this + 0x7C) as u32, (stack + 8) as u32);
    let local_20_2 = u32::from(read_u16(stack + 0x18));
    write_u16(stack + 4, local_20_2 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let local_24_2 = u32::from(read_u16(stack + 0x1C));
    write_u16(stack, local_24_2 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x434) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x434) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x434) as u32, 0);
    let object_434 = read_u32(this + 0x434) as usize;
    let method = read_u32(object_434 + 0x14) as usize;
    call1(method, (this + 0x434) as u32);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806DD4C0` (`d_basesNP`), 68 bytes.
pub unsafe fn step_through_800daed0_806dd4c0(arg3: u32) -> u32 {
    call1(0x800D_AED0, arg3.wrapping_add(0x5BC));
    call1(0x800D_AED0, arg3.wrapping_add(0x61C));
    call1(0x800D_AED0, arg3.wrapping_add(0x67C));
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806DDF20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806ddf20() {
}

/// Writes fixed values, starting at `+0x720`.
///
/// # Original (untabled)
/// - Address: `0x806DDF30` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_720_806ddf30(this: usize) {
    write_u16(this + 0x720, 0x8000);
    write_u8(this + 0x724, 0x50);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806DE020` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806de020() {
}

/// Writes fixed values, starting at `+0x722`.
///
/// # Original (untabled)
/// - Address: `0x806DE030` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_722_806de030(this: usize) {
    write_u16(this + 0x722, 0);
    write_u8(this + 0x724, 0x20);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806DE050` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_18_806de050(this: usize) -> u32 {
    let field_724 = u32::from(read_u8(this + 0x724));
    write_u8(this + 0x724, field_724.wrapping_sub(1) as u8);
    if field_724.wrapping_sub(1) & 0xFF != 0 {
        return this as u32;
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call2(method, (this + 0x394) as u32, platform::rel(0x8082_DD68u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806DE080` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806de080() {
}

/// Writes fixed values, starting at `+0x720`.
///
/// # Original (untabled)
/// - Address: `0x806DE090` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_720_806de090(this: usize) {
    write_u16(this + 0x720, 0x8000);
    write_u8(this + 0x724, 0x10);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806DE140` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806de140() {
}

/// Writes fixed values, starting at `+0x724`.
///
/// # Original (untabled)
/// - Address: `0x806DE150` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_724_806de150(this: usize) {
    write_u8(this + 0x724, 0x2E);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806DE160` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_18_806de160(this: usize) -> u32 {
    let field_724 = u32::from(read_u8(this + 0x724));
    write_u8(this + 0x724, field_724.wrapping_sub(1) as u8);
    if field_724.wrapping_sub(1) & 0xFF != 0 {
        return this as u32;
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call2(method, (this + 0x394) as u32, platform::rel(0x8082_DDE8u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806DE190` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806de190() {
}

/// Writes fixed values, starting at `+0x720`.
///
/// # Original (untabled)
/// - Address: `0x806DE1A0` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_720_806de1a0(this: usize) {
    write_u16(this + 0x720, 0);
    write_u8(this + 0x724, 0x50);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806DE290` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806de290() {
}

/// Writes fixed values, starting at `+0x722`.
///
/// # Original (untabled)
/// - Address: `0x806DE2A0` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_722_806de2a0(this: usize) {
    write_u16(this + 0x722, 0);
    write_u8(this + 0x724, 0x20);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806DE2C0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_18_806de2c0(this: usize) -> u32 {
    let field_724 = u32::from(read_u8(this + 0x724));
    write_u8(this + 0x724, field_724.wrapping_sub(1) as u8);
    if field_724.wrapping_sub(1) & 0xFF != 0 {
        return this as u32;
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call2(method, (this + 0x394) as u32, platform::rel(0x8082_DE68u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806DE2F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806de2f0() {
}

/// Writes fixed values, starting at `+0x720`.
///
/// # Original (untabled)
/// - Address: `0x806DE300` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_720_806de300(this: usize) {
    write_u16(this + 0x720, 0);
    write_u8(this + 0x724, 0x10);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806DE3B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806de3b0() {
}

/// Writes fixed values, starting at `+0x724`.
///
/// # Original (untabled)
/// - Address: `0x806DE3C0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_724_806de3c0(this: usize) {
    write_u8(this + 0x724, 0x2E);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806DE3D0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_18_806de3d0(this: usize) -> u32 {
    let field_724 = u32::from(read_u8(this + 0x724));
    write_u8(this + 0x724, field_724.wrapping_sub(1) as u8);
    if field_724.wrapping_sub(1) & 0xFF != 0 {
        return this as u32;
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call2(method, (this + 0x394) as u32, platform::rel(0x8082_DCE8u32));
    result
}

/// Runs 16 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806DE4D0` (`d_basesNP`), 1576 bytes.
pub unsafe fn step_through_8015f7c0_806de4d0() -> u32 {
    // The original's frame of 0x140 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 78]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_C0F0usize));
    let global_2 = read_u32(platform::rel(0x807F_C0F4usize));
    let global_3 = read_u32(platform::rel(0x807F_C0F8usize));
    let global_4 = read_u32(platform::rel(0x807F_C0FCusize));
    let global_5 = read_u32(platform::rel(0x807F_C100usize));
    let global_6 = read_u32(platform::rel(0x807F_C104usize));
    let global_7 = read_u32(platform::rel(0x807F_C108usize));
    let global_8 = read_u32(platform::rel(0x807F_C10Cusize));
    let global_9 = read_u32(platform::rel(0x807F_C110usize));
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
    method_call(platform::rel(0x8082_DCE8u32), platform::rel(0x807F_C210u32), platform::rel(0x807F_C108u32), global_8, global_7, global_6, global_5, global_4);
    let local_11c = read_u32(stack + 0x114);
    let local_120 = read_u32(stack + 0x118);
    let local_124 = read_u32(stack + 0x11C);
    let local_110 = read_u32(stack + 0x108);
    let local_114 = read_u32(stack + 0x10C);
    let local_118 = read_u32(stack + 0x110);
    let local_104 = read_u32(stack + 0xFC);
    let local_108 = read_u32(stack + 0x100);
    let local_10c = read_u32(stack + 0x104);
    write_u32(platform::rel(0x8082_DCE8usize), platform::rel(0x807F_C374u32));
    write_u32(platform::rel(0x8082_DCF4usize), local_11c);
    write_u32(platform::rel(0x8082_DCF8usize), local_120);
    write_u32(platform::rel(0x8082_DCFCusize), local_124);
    write_u32(platform::rel(0x8082_DD00usize), local_110);
    write_u32(platform::rel(0x8082_DD04usize), local_114);
    write_u32(platform::rel(0x8082_DD08usize), local_118);
    write_u32(platform::rel(0x8082_DD0Cusize), local_104);
    write_u32(platform::rel(0x8082_DD10usize), local_108);
    write_u32(platform::rel(0x8082_DD14usize), local_10c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_DCE8u32), platform::rel(0x806D_EB00u32), platform::rel(0x8082_DCD8u32), local_108, local_104, local_118, local_114, local_110);
    let global_10 = read_u32(platform::rel(0x807F_C114usize));
    let global_11 = read_u32(platform::rel(0x807F_C118usize));
    let global_12 = read_u32(platform::rel(0x807F_C11Cusize));
    let global_13 = read_u32(platform::rel(0x807F_C120usize));
    let global_14 = read_u32(platform::rel(0x807F_C124usize));
    let global_15 = read_u32(platform::rel(0x807F_C128usize));
    let global_16 = read_u32(platform::rel(0x807F_C12Cusize));
    let global_17 = read_u32(platform::rel(0x807F_C130usize));
    let global_18 = read_u32(platform::rel(0x807F_C134usize));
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
    method_call(platform::rel(0x8082_DD28u32), platform::rel(0x807F_C23Cu32), platform::rel(0x807F_C12Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x8082_DD28usize), platform::rel(0x807F_C374u32));
    write_u32(platform::rel(0x8082_DD34usize), local_f8);
    write_u32(platform::rel(0x8082_DD38usize), local_fc);
    write_u32(platform::rel(0x8082_DD3Cusize), local_100);
    write_u32(platform::rel(0x8082_DD40usize), local_ec);
    write_u32(platform::rel(0x8082_DD44usize), local_f0);
    write_u32(platform::rel(0x8082_DD48usize), local_f4);
    write_u32(platform::rel(0x8082_DD4Cusize), local_e0);
    write_u32(platform::rel(0x8082_DD50usize), local_e4);
    write_u32(platform::rel(0x8082_DD54usize), local_e8);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_DD28u32), platform::rel(0x806D_EB00u32), platform::rel(0x8082_DD18u32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_19 = read_u32(platform::rel(0x807F_C138usize));
    let global_20 = read_u32(platform::rel(0x807F_C13Cusize));
    let global_21 = read_u32(platform::rel(0x807F_C140usize));
    let global_22 = read_u32(platform::rel(0x807F_C144usize));
    let global_23 = read_u32(platform::rel(0x807F_C148usize));
    let global_24 = read_u32(platform::rel(0x807F_C14Cusize));
    let global_25 = read_u32(platform::rel(0x807F_C150usize));
    let global_26 = read_u32(platform::rel(0x807F_C154usize));
    let global_27 = read_u32(platform::rel(0x807F_C158usize));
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
    method_call(platform::rel(0x8082_DD68u32), platform::rel(0x807F_C268u32), platform::rel(0x807F_C150u32), global_26, global_25, global_24, global_23, global_22);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x8082_DD68usize), platform::rel(0x807F_C374u32));
    write_u32(platform::rel(0x8082_DD74usize), local_d4);
    write_u32(platform::rel(0x8082_DD78usize), local_d8);
    write_u32(platform::rel(0x8082_DD7Cusize), local_dc);
    write_u32(platform::rel(0x8082_DD80usize), local_c8);
    write_u32(platform::rel(0x8082_DD84usize), local_cc);
    write_u32(platform::rel(0x8082_DD88usize), local_d0);
    write_u32(platform::rel(0x8082_DD8Cusize), local_bc);
    write_u32(platform::rel(0x8082_DD90usize), local_c0);
    write_u32(platform::rel(0x8082_DD94usize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_DD68u32), platform::rel(0x806D_EB00u32), platform::rel(0x8082_DD58u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_28 = read_u32(platform::rel(0x807F_C15Cusize));
    let global_29 = read_u32(platform::rel(0x807F_C160usize));
    let global_30 = read_u32(platform::rel(0x807F_C164usize));
    let global_31 = read_u32(platform::rel(0x807F_C168usize));
    let global_32 = read_u32(platform::rel(0x807F_C16Cusize));
    let global_33 = read_u32(platform::rel(0x807F_C170usize));
    let global_34 = read_u32(platform::rel(0x807F_C174usize));
    let global_35 = read_u32(platform::rel(0x807F_C178usize));
    let global_36 = read_u32(platform::rel(0x807F_C17Cusize));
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
    method_call(platform::rel(0x8082_DDA8u32), platform::rel(0x807F_C294u32), platform::rel(0x807F_C174u32), global_35, global_34, global_33, global_32, global_31);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x8082_DDA8usize), platform::rel(0x807F_C374u32));
    write_u32(platform::rel(0x8082_DDB4usize), local_b0);
    write_u32(platform::rel(0x8082_DDB8usize), local_b4);
    write_u32(platform::rel(0x8082_DDBCusize), local_b8);
    write_u32(platform::rel(0x8082_DDC0usize), local_a4);
    write_u32(platform::rel(0x8082_DDC4usize), local_a8);
    write_u32(platform::rel(0x8082_DDC8usize), local_ac);
    write_u32(platform::rel(0x8082_DDCCusize), local_98);
    write_u32(platform::rel(0x8082_DDD0usize), local_9c);
    write_u32(platform::rel(0x8082_DDD4usize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_DDA8u32), platform::rel(0x806D_EB00u32), platform::rel(0x8082_DD98u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_37 = read_u32(platform::rel(0x807F_C180usize));
    let global_38 = read_u32(platform::rel(0x807F_C184usize));
    let global_39 = read_u32(platform::rel(0x807F_C188usize));
    let global_40 = read_u32(platform::rel(0x807F_C18Cusize));
    let global_41 = read_u32(platform::rel(0x807F_C190usize));
    let global_42 = read_u32(platform::rel(0x807F_C194usize));
    let global_43 = read_u32(platform::rel(0x807F_C198usize));
    let global_44 = read_u32(platform::rel(0x807F_C19Cusize));
    let global_45 = read_u32(platform::rel(0x807F_C1A0usize));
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
    method_call(platform::rel(0x8082_DDE8u32), platform::rel(0x807F_C2C8u32), platform::rel(0x807F_C198u32), global_44, global_43, global_42, global_41, global_40);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_DDE8usize), platform::rel(0x807F_C374u32));
    write_u32(platform::rel(0x8082_DDF4usize), local_8c);
    write_u32(platform::rel(0x8082_DDF8usize), local_90);
    write_u32(platform::rel(0x8082_DDFCusize), local_94);
    write_u32(platform::rel(0x8082_DE00usize), local_80);
    write_u32(platform::rel(0x8082_DE04usize), local_84);
    write_u32(platform::rel(0x8082_DE08usize), local_88);
    write_u32(platform::rel(0x8082_DE0Cusize), local_74);
    write_u32(platform::rel(0x8082_DE10usize), local_78);
    write_u32(platform::rel(0x8082_DE14usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_DDE8u32), platform::rel(0x806D_EB00u32), platform::rel(0x8082_DDD8u32), local_78, local_74, local_88, local_84, local_80);
    let global_46 = read_u32(platform::rel(0x807F_C1A4usize));
    let global_47 = read_u32(platform::rel(0x807F_C1A8usize));
    let global_48 = read_u32(platform::rel(0x807F_C1ACusize));
    let global_49 = read_u32(platform::rel(0x807F_C1B0usize));
    let global_50 = read_u32(platform::rel(0x807F_C1B4usize));
    let global_51 = read_u32(platform::rel(0x807F_C1B8usize));
    let global_52 = read_u32(platform::rel(0x807F_C1BCusize));
    let global_53 = read_u32(platform::rel(0x807F_C1C0usize));
    let global_54 = read_u32(platform::rel(0x807F_C1C4usize));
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
    method_call(platform::rel(0x8082_DE28u32), platform::rel(0x807F_C2F0u32), platform::rel(0x807F_C1BCu32), global_53, global_52, global_51, global_50, global_49);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_DE28usize), platform::rel(0x807F_C374u32));
    write_u32(platform::rel(0x8082_DE34usize), local_68);
    write_u32(platform::rel(0x8082_DE38usize), local_6c);
    write_u32(platform::rel(0x8082_DE3Cusize), local_70);
    write_u32(platform::rel(0x8082_DE40usize), local_5c);
    write_u32(platform::rel(0x8082_DE44usize), local_60);
    write_u32(platform::rel(0x8082_DE48usize), local_64);
    write_u32(platform::rel(0x8082_DE4Cusize), local_50);
    write_u32(platform::rel(0x8082_DE50usize), local_54);
    write_u32(platform::rel(0x8082_DE54usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_DE28u32), platform::rel(0x806D_EB00u32), platform::rel(0x8082_DE18u32), local_54, local_50, local_64, local_60, local_5c);
    let global_55 = read_u32(platform::rel(0x807F_C1C8usize));
    let global_56 = read_u32(platform::rel(0x807F_C1CCusize));
    let global_57 = read_u32(platform::rel(0x807F_C1D0usize));
    let global_58 = read_u32(platform::rel(0x807F_C1D4usize));
    let global_59 = read_u32(platform::rel(0x807F_C1D8usize));
    let global_60 = read_u32(platform::rel(0x807F_C1DCusize));
    let global_61 = read_u32(platform::rel(0x807F_C1E0usize));
    let global_62 = read_u32(platform::rel(0x807F_C1E4usize));
    let global_63 = read_u32(platform::rel(0x807F_C1E8usize));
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
    method_call(platform::rel(0x8082_DE68u32), platform::rel(0x807F_C318u32), platform::rel(0x807F_C1E0u32), global_62, global_61, global_60, global_59, global_58);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_DE68usize), platform::rel(0x807F_C374u32));
    write_u32(platform::rel(0x8082_DE74usize), local_44);
    write_u32(platform::rel(0x8082_DE78usize), local_48);
    write_u32(platform::rel(0x8082_DE7Cusize), local_4c);
    write_u32(platform::rel(0x8082_DE80usize), local_38);
    write_u32(platform::rel(0x8082_DE84usize), local_3c);
    write_u32(platform::rel(0x8082_DE88usize), local_40);
    write_u32(platform::rel(0x8082_DE8Cusize), local_2c);
    write_u32(platform::rel(0x8082_DE90usize), local_30);
    write_u32(platform::rel(0x8082_DE94usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_DE68u32), platform::rel(0x806D_EB00u32), platform::rel(0x8082_DE58u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_64 = read_u32(platform::rel(0x807F_C1ECusize));
    let global_65 = read_u32(platform::rel(0x807F_C1F0usize));
    let global_66 = read_u32(platform::rel(0x807F_C1F4usize));
    let global_67 = read_u32(platform::rel(0x807F_C1F8usize));
    let global_68 = read_u32(platform::rel(0x807F_C1FCusize));
    let global_69 = read_u32(platform::rel(0x807F_C200usize));
    let global_70 = read_u32(platform::rel(0x807F_C204usize));
    let global_71 = read_u32(platform::rel(0x807F_C208usize));
    let global_72 = read_u32(platform::rel(0x807F_C20Cusize));
    write_u32(stack, global_64);
    write_u32(stack + 4, global_65);
    write_u32(stack + 8, global_66);
    write_u32(stack + 0xC, global_67);
    write_u32(stack + 0x10, global_68);
    write_u32(stack + 0x14, global_69);
    write_u32(stack + 0x18, global_70);
    write_u32(stack + 0x1C, global_71);
    write_u32(stack + 0x20, global_72);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_DEA8u32), platform::rel(0x807F_C344u32), platform::rel(0x807F_C204u32), global_71, global_70, global_69, global_68, global_67);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_DEA8usize), platform::rel(0x807F_C374u32));
    write_u32(platform::rel(0x8082_DEB4usize), local_20);
    write_u32(platform::rel(0x8082_DEB8usize), local_24);
    write_u32(platform::rel(0x8082_DEBCusize), local_28);
    write_u32(platform::rel(0x8082_DEC0usize), local_14);
    write_u32(platform::rel(0x8082_DEC4usize), local_18);
    write_u32(platform::rel(0x8082_DEC8usize), local_1c);
    write_u32(platform::rel(0x8082_DECCusize), global_64);
    write_u32(platform::rel(0x8082_DED0usize), local_c);
    write_u32(platform::rel(0x8082_DED4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_16 = method_call(platform::rel(0x8082_DEA8u32), platform::rel(0x806D_EB00u32), platform::rel(0x8082_DE98u32), local_c, global_64, local_1c, local_18, local_14);
    result_16
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806DEB60` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806deb60(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806DEBF0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806debf0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806DF100` (`d_basesNP`), 104 bytes.
pub unsafe fn step_through_virtual_806df100(this: usize) -> u32 {
    let object_3f4 = read_u32(this + 0x3F4) as usize;
    let method = read_u32(object_3f4 + 0x14) as usize;
    call1(method, (this + 0x3F4) as u32);
    let object_6ac = read_u32(this + 0x6AC) as usize;
    let method_3 = read_u32(object_6ac + 0x14) as usize;
    call1(method_3, (this + 0x6AC) as u32);
    let object_434 = read_u32(this + 0x434) as usize;
    let method_2 = read_u32(object_434 + 0x14) as usize;
    call1(method_2, (this + 0x434) as u32);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806DF170` (`d_basesNP`), 76 bytes.
pub unsafe fn step_through_800daed0_806df170(arg3: u32) -> u32 {
    call1(0x800D_AED0, arg3.wrapping_add(0x474));
    call1(0x800D_AED0, arg3.wrapping_add(0x4D4));
    call1(0x800D_AED0, arg3.wrapping_add(0x534));
    call1(0x800D_AED0, arg3.wrapping_add(0x594));
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806DFCA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806dfca0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806DFCB0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806dfcb0() {
}

/// Stores 4 fields, starting at `+0x348`.
///
/// # Original (untabled)
/// - Address: `0x806DFD40` (`d_basesNP`), 88 bytes.
pub unsafe fn copy_into_348_806dfd40(this: usize) {
    let field_658 = read_u32(this + 0x658);
    if field_658 == 0 {
        let field_650 = read_u32(this + 0x650);
        write_u8(this + 0x348, 0);
        let field_7f834570 = read_f32(((field_650 << 2).wrapping_add(platform::rel(0x807C_BA90u32))) as usize);
        write_f32(this + 0xEC, field_7f834570);
        return;
    }
    let field_650_2 = read_u32(this + 0x650);
    write_u8(this + 0x348, 1);
    let field_7f834570_2 = read_f32(((field_650_2 << 2).wrapping_add(platform::rel(0x807C_BA90u32))) as usize);
    write_f32(this + 0xEC, -field_7f834570_2);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806DFDA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806dfda0() {
}

/// Writes fixed values, starting at `+0x664`.
///
/// # Original (untabled)
/// - Address: `0x806DFF50` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_664_806dff50(this: usize) {
    write_u32(this + 0x664, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806DFF60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806dff60() {
}

/// Stores 13 fields, starting at `+0xEC`.
///
/// # Original (untabled)
/// - Address: `0x806E0050` (`d_basesNP`), 164 bytes.
pub unsafe fn copy_into_ec_806e0050(this: usize, value1: f32) -> f32 {
    let field_6a8 = u32::from(read_u8(this + 0x6A8));
    let chosen: f32;
    if field_6a8 == 0 {
        let field_658 = read_u32(this + 0x658);
        if field_658 == 0 {
            let global = read_f32(platform::rel(0x807C_BA9Cusize));
            write_f32(this + 0xEC, global);
            write_u8(this + 0x348, 1);
        } else {
            let global_2 = read_f32(platform::rel(0x807C_BAA0usize));
            write_f32(this + 0xEC, global_2);
            write_u8(this + 0x348, 0);
        }
        let field_ec = read_f32(this + 0xEC);
        write_f32(this + 0x64C, field_ec);
        chosen = value1;
    } else {
        let field_658_2 = read_u32(this + 0x658);
        write_u32(this + 0x660, 0xA);
        let chosen_2: f32;
        if field_658_2 == 0 {
            let global_3 = read_f32(platform::rel(0x807C_BAA4usize));
            let global_4 = read_f32(platform::rel(0x807C_BA9Cusize));
            write_f32(this + 0xEC, global_3);
            write_f32(this + 0x64C, global_4);
            write_u8(this + 0x348, 1);
            chosen_2 = global_3;
        } else {
            let global_5 = read_f32(platform::rel(0x807C_BAA8usize));
            let global_6 = read_f32(platform::rel(0x807C_BAA0usize));
            write_f32(this + 0xEC, global_5);
            write_f32(this + 0x64C, global_6);
            write_u8(this + 0x348, 0);
            chosen_2 = global_5;
        }
        chosen = chosen_2;
    }
    let field_602 = read_u16(this + 0x602) as i16 as u32;
    write_u16(this + 0x5F4, field_602 as u16);
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806E0100` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806e0100() {
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E0330` (`d_basesNP`), 172 bytes.
pub unsafe fn step_through_80169d20_806e0330(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_9D20, arg3.wrapping_add(0x6AC), 0xFFFF_FFFF);
        call4(0x802D_CA98, arg3.wrapping_add(0x474), platform::rel(0x8066_91D0u32), 0x60, 4);
        call2(0x8016_9D20, arg3.wrapping_add(0x434), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x3F4), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x3D4), 0xFFFF_FFFF);
        if arg3 != 0 {
            call2(0x8006_71B0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E03E0` (`d_basesNP`), 824 bytes.
pub unsafe fn step_through_8015f7c0_806e03e0() -> u32 {
    // The original's frame of 0xb0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 42]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_C510usize));
    let global_2 = read_u32(platform::rel(0x807F_C514usize));
    let global_3 = read_u32(platform::rel(0x807F_C518usize));
    let global_4 = read_u32(platform::rel(0x807F_C51Cusize));
    let global_5 = read_u32(platform::rel(0x807F_C520usize));
    let global_6 = read_u32(platform::rel(0x807F_C524usize));
    let global_7 = read_u32(platform::rel(0x807F_C528usize));
    let global_8 = read_u32(platform::rel(0x807F_C52Cusize));
    let global_9 = read_u32(platform::rel(0x807F_C530usize));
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
    method_call(platform::rel(0x8082_DEE8u32), platform::rel(0x807F_C5A0u32), platform::rel(0x807F_C528u32), global_8, global_7, global_6, global_5, global_4);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_DEE8usize), platform::rel(0x807F_C644u32));
    write_u32(platform::rel(0x8082_DEF4usize), local_8c);
    write_u32(platform::rel(0x8082_DEF8usize), local_90);
    write_u32(platform::rel(0x8082_DEFCusize), local_94);
    write_u32(platform::rel(0x8082_DF00usize), local_80);
    write_u32(platform::rel(0x8082_DF04usize), local_84);
    write_u32(platform::rel(0x8082_DF08usize), local_88);
    write_u32(platform::rel(0x8082_DF0Cusize), local_74);
    write_u32(platform::rel(0x8082_DF10usize), local_78);
    write_u32(platform::rel(0x8082_DF14usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_DEE8u32), platform::rel(0x806E_0720u32), platform::rel(0x8082_DED8u32), local_78, local_74, local_88, local_84, local_80);
    let global_10 = read_u32(platform::rel(0x807F_C534usize));
    let global_11 = read_u32(platform::rel(0x807F_C538usize));
    let global_12 = read_u32(platform::rel(0x807F_C53Cusize));
    let global_13 = read_u32(platform::rel(0x807F_C540usize));
    let global_14 = read_u32(platform::rel(0x807F_C544usize));
    let global_15 = read_u32(platform::rel(0x807F_C548usize));
    let global_16 = read_u32(platform::rel(0x807F_C54Cusize));
    let global_17 = read_u32(platform::rel(0x807F_C550usize));
    let global_18 = read_u32(platform::rel(0x807F_C554usize));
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
    method_call(platform::rel(0x8082_DF28u32), platform::rel(0x807F_C5C8u32), platform::rel(0x807F_C54Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_DF28usize), platform::rel(0x807F_C644u32));
    write_u32(platform::rel(0x8082_DF34usize), local_68);
    write_u32(platform::rel(0x8082_DF38usize), local_6c);
    write_u32(platform::rel(0x8082_DF3Cusize), local_70);
    write_u32(platform::rel(0x8082_DF40usize), local_5c);
    write_u32(platform::rel(0x8082_DF44usize), local_60);
    write_u32(platform::rel(0x8082_DF48usize), local_64);
    write_u32(platform::rel(0x8082_DF4Cusize), local_50);
    write_u32(platform::rel(0x8082_DF50usize), local_54);
    write_u32(platform::rel(0x8082_DF54usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_DF28u32), platform::rel(0x806E_0720u32), platform::rel(0x8082_DF18u32), local_54, local_50, local_64, local_60, local_5c);
    let global_19 = read_u32(platform::rel(0x807F_C558usize));
    let global_20 = read_u32(platform::rel(0x807F_C55Cusize));
    let global_21 = read_u32(platform::rel(0x807F_C560usize));
    let global_22 = read_u32(platform::rel(0x807F_C564usize));
    let global_23 = read_u32(platform::rel(0x807F_C568usize));
    let global_24 = read_u32(platform::rel(0x807F_C56Cusize));
    let global_25 = read_u32(platform::rel(0x807F_C570usize));
    let global_26 = read_u32(platform::rel(0x807F_C574usize));
    let global_27 = read_u32(platform::rel(0x807F_C578usize));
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
    method_call(platform::rel(0x8082_DF68u32), platform::rel(0x807F_C5F0u32), platform::rel(0x807F_C570u32), global_26, global_25, global_24, global_23, global_22);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_DF68usize), platform::rel(0x807F_C644u32));
    write_u32(platform::rel(0x8082_DF74usize), local_44);
    write_u32(platform::rel(0x8082_DF78usize), local_48);
    write_u32(platform::rel(0x8082_DF7Cusize), local_4c);
    write_u32(platform::rel(0x8082_DF80usize), local_38);
    write_u32(platform::rel(0x8082_DF84usize), local_3c);
    write_u32(platform::rel(0x8082_DF88usize), local_40);
    write_u32(platform::rel(0x8082_DF8Cusize), local_2c);
    write_u32(platform::rel(0x8082_DF90usize), local_30);
    write_u32(platform::rel(0x8082_DF94usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_DF68u32), platform::rel(0x806E_0720u32), platform::rel(0x8082_DF58u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_28 = read_u32(platform::rel(0x807F_C57Cusize));
    let global_29 = read_u32(platform::rel(0x807F_C580usize));
    let global_30 = read_u32(platform::rel(0x807F_C584usize));
    let global_31 = read_u32(platform::rel(0x807F_C588usize));
    let global_32 = read_u32(platform::rel(0x807F_C58Cusize));
    let global_33 = read_u32(platform::rel(0x807F_C590usize));
    let global_34 = read_u32(platform::rel(0x807F_C594usize));
    let global_35 = read_u32(platform::rel(0x807F_C598usize));
    let global_36 = read_u32(platform::rel(0x807F_C59Cusize));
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
    method_call(platform::rel(0x8082_DFA8u32), platform::rel(0x807F_C618u32), platform::rel(0x807F_C594u32), global_35, global_34, global_33, global_32, global_31);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_DFA8usize), platform::rel(0x807F_C644u32));
    write_u32(platform::rel(0x8082_DFB4usize), local_20);
    write_u32(platform::rel(0x8082_DFB8usize), local_24);
    write_u32(platform::rel(0x8082_DFBCusize), local_28);
    write_u32(platform::rel(0x8082_DFC0usize), local_14);
    write_u32(platform::rel(0x8082_DFC4usize), local_18);
    write_u32(platform::rel(0x8082_DFC8usize), local_1c);
    write_u32(platform::rel(0x8082_DFCCusize), global_28);
    write_u32(platform::rel(0x8082_DFD0usize), local_c);
    write_u32(platform::rel(0x8082_DFD4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_8 = method_call(platform::rel(0x8082_DFA8u32), platform::rel(0x806E_0720u32), platform::rel(0x8082_DF98u32), local_c, global_28, local_1c, local_18, local_14);
    result_8
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E0780` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806e0780(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806E0810` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806e0810(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E0950` (`d_basesNP`), 568 bytes.
pub unsafe fn step_through_806e0d60_806e0950(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    write_u32(stack + 8, 0x4330_0000);
    write_u32(stack + 0x10, 0x4330_0000);
    write_u32(this + 0x654, 1);
    call2(platform::rel(0x806E_0D60usize), this as u32, 0x4330_0000);
    let field_4 = read_u32(this + 4);
    write_u32(stack + 0xC, 0x38u32 ^ 0x8000_0000);
    write_u32(stack + 0x14, 0x70u32 ^ 0x8000_0000);
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_BAE8usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_BAE8usize) + 4)));
    let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    let local_18 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    write_u32(this + 0x6FC, field_4 >> 28);
    write_u32(this + 0x658, (field_4 >> 24) & 0xF);
    write_u32(this + 0x650, (field_4 >> 4) & 0xF);
    write_f32(this + 0x644, fsubs(local_18, global));
    let method_call = platform::guest_fn!(platform::rel(0x806D_F630usize), fn(u32, u32, u32, f32, f32) -> u32);
    method_call(this as u32, (field_4 >> 24) & 0xF, field_4 >> 28, fsubs(local_10, global), global as f32);
    let field_ac = read_f32(this + 0xAC);
    let global_2 = read_f32(platform::rel(0x807C_BAD8usize));
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x620, field_ac);
    write_f32(this + 0x624, field_b0);
    write_f32(this + 0x628, field_b4);
    write_f32(this + 0x60C, field_b0);
    write_f32(this + 0x610, field_b4);
    write_f32(this + 0x608, fadds(f64::from(field_ac), f64::from(fsubs(local_10, global))));
    write_f32(this + 0x614, global_2);
    write_f32(this + 0x618, global_2);
    write_f32(this + 0x61C, global_2);
    write_u16(this + 0x638, 0);
    write_u16(this + 0x63A, 0);
    write_u16(this + 0x63C, 0);
    let chosen: u32;
    if (field_4 >> 16) & 0xFF == 0 {
        chosen = 8;
    } else {
        chosen = (field_4 >> 16) & 0xFF;
    }
    let chosen_2: u32;
    if (field_4 >> 8) & 0xFF == 0 {
        chosen_2 = 8;
    } else {
        chosen_2 = (field_4 >> 8) & 0xFF;
    }
    write_u32(stack + 0xC, chosen_2);
    let field_6fc = read_u32(this + 0x6FC);
    let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_BAF0usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_BAF0usize) + 4)));
    let local_10_2 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    let global_4 = read_f32(platform::rel(0x807C_BADCusize));
    write_f32(this + 0x648, (f64::from(global_4) * f64::from(fsubs(local_10_2, global_3))) as f32);
    if field_6fc == 0 {
        let chosen_3: u32;
        if chosen > chosen_2 {
            chosen_3 = chosen_2;
        } else {
            chosen_3 = chosen;
        }
        write_u32(stack + 0x14, chosen_3);
        let global_5 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_BAF0usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_BAF0usize) + 4)));
        let local_18_2 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
        let global_6 = read_f32(platform::rel(0x807C_BADCusize));
        let field_b0_2 = read_f32(this + 0xB0);
        write_f32(this + 0xB0, fadds(f64::from(field_b0_2), f64::from((f64::from(global_6) * f64::from(fsubs(local_18_2, global_5))) as f32)));
    }
    let global_7 = read_f32(platform::rel(0x807C_BAC8usize));
    let global_8 = read_f32(platform::rel(0x807C_BACCusize));
    let global_9 = read_f32(platform::rel(0x807C_BAD4usize));
    let global_10 = read_f32(platform::rel(0x807C_BAD0usize));
    let global_11 = read_f32(platform::rel(0x807C_BAE0usize));
    let global_12 = read_f32(platform::rel(0x807C_BAE4usize));
    write_f32(this + 0x320, global_7);
    write_f32(this + 0x324, global_8);
    write_f32(this + 0x318, global_10);
    write_f32(this + 0x31C, global_9);
    write_f32(this + 0x328, global_11);
    write_f32(this + 0x32C, global_12);
    write_u32(stack, 0x80);
    let method_call = platform::guest_fn!(0x800D_F860, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x5F4) as u32, 0x40, 0x20, 2, 0x800, 0, 0, 8, global_11, global_9, global_10, global_8, global_7);
    let result_4 = call1(platform::rel(0x806E_0DC0usize), this as u32);
    if result_4 == 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394 + 0x18) as usize;
        call2(method_2, (this + 0x394) as u32, platform::rel(0x8082_DFE8u32));
    } else {
        call2(platform::rel(0x806E_0E20usize), this as u32, result_4);
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394_2 + 0x18) as usize;
        call2(method, (this + 0x394) as u32, platform::rel(0x8082_DEE8u32));
    }
    1
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E0B90` (`d_basesNP`), 276 bytes.
pub unsafe fn step_through_806dfa60_806e0b90(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_394 = read_u32(this + 0x394) as usize;
    let method_4 = read_u32(object_394 + 0x10) as usize;
    call1(method_4, (this + 0x394) as u32);
    call1(platform::rel(0x806D_FA60usize), this as u32);
    let global = read_u16(platform::rel(0x807C_BA24usize)) as i16 as u32;
    let global_2 = read_u16(platform::rel(0x807C_BA26usize)) as i16 as u32;
    let global_3 = read_u16(platform::rel(0x807C_BA28usize)) as i16 as u32;
    let global_4 = read_u16(platform::rel(0x807C_BA2Ausize)) as i16 as u32;
    let global_5 = read_u16(platform::rel(0x807C_BA2Cusize)) as i16 as u32;
    write_u16(this + 0x602, global as u16);
    write_u16(this + 0x5F8, global_2 as u16);
    write_u16(this + 0x5FA, global_3 as u16);
    write_u16(this + 0x5FE, global_4 as u16);
    write_u16(this + 0x600, global_5 as u16);
    call6(0x800D_F890, (this + 0x5F4) as u32, global_4, global_3, global_2, platform::rel(0x807C_BA24u32), global);
    let object_4d4 = read_u32(this + 0x4D4) as usize;
    let method_2 = read_u32(object_4d4 + 0xC) as usize;
    call1(method_2, (this + 0x4D4) as u32);
    let object_534 = read_u32(this + 0x534) as usize;
    let method = read_u32(object_534 + 0xC) as usize;
    call1(method, (this + 0x534) as u32);
    let object_594 = read_u32(this + 0x594) as usize;
    let method_3 = read_u32(object_594 + 0xC) as usize;
    call1(method_3, (this + 0x594) as u32);
    let field_628 = read_f32(this + 0x628);
    let field_b4 = read_f32(this + 0xB4);
    let field_624 = read_f32(this + 0x624);
    let field_b0 = read_f32(this + 0xB0);
    let field_620 = read_f32(this + 0x620);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack + 8, fsubs(f64::from(field_628), f64::from(field_b4)));
    write_f32(stack + 4, fsubs(f64::from(field_624), f64::from(field_b0)));
    write_f32(stack, fsubs(f64::from(field_620), f64::from(field_ac)));
    write_f32(this + 0x62C, fsubs(f64::from(field_620), f64::from(field_ac)));
    write_f32(this + 0x630, fsubs(f64::from(field_624), f64::from(field_b0)));
    write_f32(this + 0x634, fsubs(f64::from(field_628), f64::from(field_b4)));
    let method_call = platform::guest_fn!(0x8006_4F50, fn(u32, u32, f32, f32, f32) -> u32);
    method_call(this as u32, 0, field_620, fsubs(f64::from(field_624), f64::from(field_b0)), fsubs(f64::from(field_628), f64::from(field_b4)));
    call1(platform::rel(0x806D_F2C0usize), this as u32);
    call1(platform::rel(0x806D_F3B0usize), this as u32);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E0CB0` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_virtual_806e0cb0(this: usize) -> u32 {
    let object_3f4 = read_u32(this + 0x3F4) as usize;
    let method = read_u32(object_3f4 + 0x14) as usize;
    call1(method, (this + 0x3F4) as u32);
    let object_434 = read_u32(this + 0x434) as usize;
    let method_2 = read_u32(object_434 + 0x14) as usize;
    call1(method_2, (this + 0x434) as u32);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E0D10` (`d_basesNP`), 68 bytes.
pub unsafe fn step_through_800daed0_806e0d10(arg3: u32) -> u32 {
    call1(0x800D_AED0, arg3.wrapping_add(0x4D4));
    call1(0x800D_AED0, arg3.wrapping_add(0x534));
    call1(0x800D_AED0, arg3.wrapping_add(0x594));
    1
}

/// Calls `0x80162D00`.
///
/// # Original (untabled)
/// - Address: `0x806E0E30` (`d_basesNP`), 76 bytes.
pub unsafe fn call_80162d00_806e0e30(this: usize) -> u32 {
    let field_700 = read_u32(this + 0x700);
    let result = call1(0x8016_2D00, field_700);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let field_6aa = read_u16(result.wrapping_add(0x6AA) as usize) as i16 as u32;
        write_u16(this + 0x6AA, field_6aa as u16);
        let field_65c = read_u32(result.wrapping_add(0x65C) as usize);
        chosen = field_65c;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806E0E80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806e0e80() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806E0E90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806e0e90() {
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E0F00` (`d_basesNP`), 176 bytes.
pub unsafe fn step_through_80169d20_806e0f00(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8016_9D20, arg3.wrapping_add(0x6AC), 0xFFFF_FFFF);
            call4(0x802D_CA98, arg3.wrapping_add(0x474), platform::rel(0x8066_91D0u32), 0x60, 4);
            call2(0x8016_9D20, arg3.wrapping_add(0x434), 0xFFFF_FFFF);
            call2(0x8016_9D20, arg3.wrapping_add(0x3F4), 0xFFFF_FFFF);
            call2(0x8006_9060, arg3.wrapping_add(0x3D4), 0xFFFF_FFFF);
            if arg3 != 0 {
                call2(0x8006_71B0, arg3, 0);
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
/// - Address: `0x806E1120` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806e1120(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806E11B0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806e11b0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x806E12B0`.
///
/// # Original (untabled)
/// - Address: `0x806E1300` (`d_basesNP`), 56 bytes.
pub unsafe fn call_806e12b0_806e1300(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_BAF8usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    call1(platform::rel(0x806E_12B0usize), this as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806E1340` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806e1340() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806E1350` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806e1350() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806E1360` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806e1360() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806E1370` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806e1370() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806E1380` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806e1380() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806E1390` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806e1390() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806E13A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806e13a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806E13B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806e13b0() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E13C0` (`d_basesNP`), 116 bytes.
pub unsafe fn step_through_80169d20_806e13c0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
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
/// - Address: `0x806E1440` (`d_basesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_806e1440() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_C8E8usize));
    let global_2 = read_u32(platform::rel(0x807F_C8ECusize));
    let global_3 = read_u32(platform::rel(0x807F_C8F0usize));
    let global_4 = read_u32(platform::rel(0x807F_C8F4usize));
    let global_5 = read_u32(platform::rel(0x807F_C8F8usize));
    let global_6 = read_u32(platform::rel(0x807F_C8FCusize));
    let global_7 = read_u32(platform::rel(0x807F_C900usize));
    let global_8 = read_u32(platform::rel(0x807F_C904usize));
    let global_9 = read_u32(platform::rel(0x807F_C908usize));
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
    method_call(platform::rel(0x8082_E028u32), platform::rel(0x807F_C930u32), platform::rel(0x807F_C900u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_E028usize), platform::rel(0x807F_C978u32));
    write_u32(platform::rel(0x8082_E034usize), local_44);
    write_u32(platform::rel(0x8082_E038usize), local_48);
    write_u32(platform::rel(0x8082_E03Cusize), local_4c);
    write_u32(platform::rel(0x8082_E040usize), local_38);
    write_u32(platform::rel(0x8082_E044usize), local_3c);
    write_u32(platform::rel(0x8082_E048usize), local_40);
    write_u32(platform::rel(0x8082_E04Cusize), local_2c);
    write_u32(platform::rel(0x8082_E050usize), local_30);
    write_u32(platform::rel(0x8082_E054usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_E028u32), platform::rel(0x806E_1600u32), platform::rel(0x8082_E018u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x807F_C90Cusize));
    let global_11 = read_u32(platform::rel(0x807F_C910usize));
    let global_12 = read_u32(platform::rel(0x807F_C914usize));
    let global_13 = read_u32(platform::rel(0x807F_C918usize));
    let global_14 = read_u32(platform::rel(0x807F_C91Cusize));
    let global_15 = read_u32(platform::rel(0x807F_C920usize));
    let global_16 = read_u32(platform::rel(0x807F_C924usize));
    let global_17 = read_u32(platform::rel(0x807F_C928usize));
    let global_18 = read_u32(platform::rel(0x807F_C92Cusize));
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
    method_call(platform::rel(0x8082_E068u32), platform::rel(0x807F_C954u32), platform::rel(0x807F_C924u32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_E068usize), platform::rel(0x807F_C978u32));
    write_u32(platform::rel(0x8082_E074usize), local_20);
    write_u32(platform::rel(0x8082_E078usize), local_24);
    write_u32(platform::rel(0x8082_E07Cusize), local_28);
    write_u32(platform::rel(0x8082_E080usize), local_14);
    write_u32(platform::rel(0x8082_E084usize), local_18);
    write_u32(platform::rel(0x8082_E088usize), local_1c);
    write_u32(platform::rel(0x8082_E08Cusize), global_10);
    write_u32(platform::rel(0x8082_E090usize), local_c);
    write_u32(platform::rel(0x8082_E094usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8082_E068u32), platform::rel(0x806E_1600u32), platform::rel(0x8082_E058u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E1660` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806e1660(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806E16F0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806e16f0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E1AC0` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800642b0_806e1ac0(arg3: u32, arg4: u32) {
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
/// - Address: `0x806E1B20` (`d_basesNP`), 156 bytes.
pub unsafe fn create_806e1b20() -> u32 {
    let result = call1(0x8016_28C0, 0x580);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u8(result.wrapping_add(0x3D0) as usize, 0);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807F_CAC4u32));
        call1(0x8006_9020, result.wrapping_add(0x3D4));
        write_u32(result.wrapping_add(0x3F0) as usize, 0);
        call5(0x802D_C9A0, result.wrapping_add(0x3F4), 0x8016_9CD0, 0x8016_9D20, 0x40, 3);
        call1(0x800D_B130, result.wrapping_add(0x508));
    }
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E1BC0` (`d_basesNP`), 472 bytes.
pub unsafe fn step_through_800437d0_806e1bc0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    call2(0x8004_37D0, (this + 0xDC) as u32, (this + 0xB4) as u32);
    let field_4 = read_u32(this + 4);
    if (field_4 >> 4) & 0xF == 0 {
        write_u32(this + 0x574, 4);
    } else {
        write_u32(this + 0x574, (field_4 >> 4) & 0xF);
    }
    let field_574 = read_u32(this + 0x574);
    let global = read_f32(platform::rel(0x807C_BB6Cusize));
    write_u32(stack + 0x14, field_574 ^ 0x8000_0000);
    let global_2 = read_f32(platform::rel(0x807C_BB68usize));
    write_u32(stack + 0x10, 0x4330_0000);
    let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_BB80usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_BB80usize) + 4)));
    let local_18 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    let global_4 = read_f32(platform::rel(0x807C_BB58usize));
    let global_5 = read_f32(platform::rel(0x807C_BB60usize));
    let field_ac = read_f32(this + 0xAC);
    let global_6 = read_f32(platform::rel(0x807C_BB5Cusize));
    let field_7f8344e8 = read_f32(((field_4.rotate_left(4) & 0x30).wrapping_add(platform::rel(0x807C_BB18u32))) as usize);
    let field_b0 = read_f32(this + 0xB0);
    let field_7f8344e4 = read_f32(((field_4.rotate_left(4) & 0x30).wrapping_add(platform::rel(0x807C_BB1Cu32))) as usize);
    let global_7 = read_f32(platform::rel(0x807C_BB64usize));
    write_f32(this + 0x570, (f64::from(global_4) * f64::from(fsubs(local_18, global_3))) as f32);
    write_u8(this + 0x348, (field_4 & 3) as u8);
    write_u8(this + 0x578, ((field_4 >> 28) & 1) as u8);
    write_f32(this + 0xAC, fadds(f64::from(field_ac), f64::from(field_7f8344e8)));
    write_f32(this + 0xB0, fadds(f64::from(field_b0), f64::from(field_7f8344e4)));
    write_f32(this + 0xDC, global_6);
    write_f32(this + 0xE0, global_5);
    write_f32(this + 0xE4, global_7);
    write_f32(this + 0x568, (f64::from(global_5) * f64::from((f64::from(global_4) * f64::from(fsubs(local_18, global_3))) as f32)) as f32);
    write_f32(this + 0x56C, global_2);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global);
    write_u32(this + 0x500, field_574);
    write_f32(this + 0x4CC, global);
    write_f32(this + 0x4D0, global_2);
    write_f32(this + 0x4D4, global);
    write_u32(this + 0x504, 0);
    write_u16(this + 0x4F0, 0);
    write_u16(this + 0x4F2, 0);
    write_u16(this + 0x4F4, 0);
    let method_call = platform::guest_fn!(0x800C_06C0, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x3D4) as u32, field_4.rotate_left(4) & 0x30, (field_4 >> 28) & 1, field_4 & 3, field_574, field_4, global_2, (f64::from(global_5) * f64::from((f64::from(global_4) * f64::from(fsubs(local_18, global_3))) as f32)) as f32, global_7, global_5, global_6, fadds(f64::from(field_b0), f64::from(field_7f8344e4)), field_b0, fadds(f64::from(field_ac), f64::from(field_7f8344e8)));
    let field_570 = read_f32(this + 0x570);
    let global_8 = read_f32(platform::rel(0x807C_BB60usize));
    let global_9 = read_f32(platform::rel(0x807C_BB6Cusize));
    let global_10 = read_f32(platform::rel(0x807C_BB70usize));
    let global_11 = read_f32(platform::rel(0x807C_BB74usize));
    let global_12 = read_f32(platform::rel(0x807C_BB78usize));
    write_f32(this + 0x320, (f64::from(global_8) * f64::from(field_570)) as f32);
    let global_13 = read_f32(platform::rel(0x807C_BB7Cusize));
    write_f32(this + 0x324, global_10);
    write_f32(this + 0x318, field_570);
    write_f32(this + 0x31C, global_11);
    let global_14 = u32::from(read_u8(0x8042_9D28));
    write_u8(this + 0x552, global_14 as u8);
    let method_call = platform::guest_fn!(0x800D_B180, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x508) as u32, this as u32, 0, 1, 0, global_9, global_9, global_9, fadds(f64::from(global_12), f64::from(field_570)), global_13, global_11, global_10, field_570);
    call1(0x800D_AE80, (this + 0x508) as u32);
    let global_15 = read_f32(platform::rel(0x807C_BB6Cusize));
    let field_7f8344dc = read_f32(((field_4.rotate_left(4) & 0x30).wrapping_add(platform::rel(0x807C_BB24u32))) as usize);
    let field_7f8344e0 = read_f32(((field_4.rotate_left(4) & 0x30).wrapping_add(platform::rel(0x807C_BB20u32))) as usize);
    write_f32(this + 0xE8, field_7f8344e0);
    let field_570_2 = read_f32(this + 0x570);
    write_f32(this + 0xEC, field_7f8344dc);
    write_f32(this + 0xF0, global_15);
    write_f32(this + 0xF4, field_7f8344e0);
    write_f32(this + 0xF8, field_7f8344dc);
    write_f32(this + 0xFC, global_15);
    write_f32(this + 0x114, global_15);
    let method_call = platform::guest_fn!(0x800C_0750, fn(u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x3D4) as u32, (this + 0xAC) as u32, field_570_2, field_7f8344e0, field_7f8344dc);
    1
}

/// Calls `0x800C07B0`.
///
/// # Original (untabled)
/// - Address: `0x806E1F10` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_800c07b0_806e1f10(arg3: u32) -> u32 {
    call1(0x800C_07B0, arg3.wrapping_add(0x3D4));
    1
}

/// Calls `0x800DAED0`.
///
/// # Original (untabled)
/// - Address: `0x806E1F40` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_800daed0_806e1f40(arg3: u32) -> u32 {
    call1(0x800D_AED0, arg3.wrapping_add(0x508));
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E1F70` (`d_basesNP`), 168 bytes.
pub unsafe fn step_through_800dae00_806e1f70(arg3: u32, arg4: u32) {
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

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x806E2020` (`d_basesNP`), 140 bytes.
pub unsafe fn create_806e2020() -> u32 {
    let result = call1(0x8016_28C0, 0x8D0);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807F_CC18u32));
        call2(0x8006_9020, result.wrapping_add(0x3D0), platform::rel(0x807F_CC18u32));
        write_u32(result.wrapping_add(0x3EC) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x3F0));
        call5(0x802D_C9A0, result.wrapping_add(0x430), platform::rel(0x806E_20B0u32), platform::rel(0x806E_2100u32), 0xE0, 4);
        call1(0x800C_0D70, result.wrapping_add(0x7BC));
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E2270` (`d_basesNP`), 72 bytes.
pub unsafe fn step_through_806e25d0_806e2270(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x806E_25D0usize), this as u32);
    1
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806E22C0` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_0_806e22c0(arg3: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg3 as usize, Descriptor::new(arg3.wrapping_add(0x7B0) as usize));
    call1(member, receiver as u32);
    1
}

/// Calls `0x806E2510`.
///
/// # Original (untabled)
/// - Address: `0x806E22F0` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_806e2510_806e22f0(arg3: u32) -> u32 {
    call1(platform::rel(0x806E_2510usize), arg3);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806E2CF0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806e2cf0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806E2F70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806e2f70() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806E2F80` (`d_basesNP`), 68 bytes.
pub unsafe fn call_slot_18_806e2f80(this: usize) -> u32 {
    let field_358 = read_u32(this + 0x358);
    let pointer = read_u32(0x8042_A078) as usize;
    let field_35c = read_u32(this + 0x35C);
    let field_0 = read_u32(pointer);
    let field_4 = read_u32(pointer + 4);
    if (field_4 & field_35c) | (field_0 & field_358) == 0 {
        return this as u32;
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call4(method, (this + 0x394) as u32, platform::rel(0x8082_E0F0u32), field_0, field_4);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806E3080` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806e3080() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E3530` (`d_basesNP`), 256 bytes.
pub unsafe fn step_through_8015f9f0_806e3530(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x7BC) != 0 {
            if arg3.wrapping_add(0x828) != 0 {
                if arg3.wrapping_add(0x828) != 0 {
                    if arg3.wrapping_add(0x868) != 0 {
                        if arg3.wrapping_add(0x868) != 0 {
                            if arg3.wrapping_add(0x880) != 0 {
                                call2(0x8015_F9F0, arg3.wrapping_add(0x880), 0);
                            }
                        }
                    }
                    if arg3.wrapping_add(0x82C) != 0 {
                        if arg3.wrapping_add(0x82C) != 0 {
                            if arg3.wrapping_add(0x844) != 0 {
                                call2(0x8015_F9F0, arg3.wrapping_add(0x844), 0);
                            }
                        }
                    }
                }
            }
            call4(0x802D_CA98, arg3.wrapping_add(0x7BC), platform::rel(0x8060_1D10u32), 8, 7);
        }
        call4(0x802D_CA98, arg3.wrapping_add(0x430), platform::rel(0x806E_2100u32), 0xE0, 4);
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
/// - Address: `0x806E3850` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806e3850(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806E38E0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806e38e0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E3AA0` (`d_basesNP`), 216 bytes.
pub unsafe fn step_through_806e3fc0_806e3aa0(this: usize) -> u32 {
    call1(platform::rel(0x806E_3FC0usize), this as u32);
    let global = read_f32(platform::rel(0x807C_BC30usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_u16(this + 0x104, 0);
    call1(platform::rel(0x806E_3C50usize), this as u32);
    call1(platform::rel(0x806E_3EB0usize), this as u32);
    let field_4 = read_u32(this + 4);
    let field_7f8343d4 = read_u16(((field_4.rotate_left(17) & 2).wrapping_add(platform::rel(0x807C_BC2Cu32))) as usize) as i16 as u32;
    write_u16(this + 0x774, field_7f8343d4 as u16);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call3(method, (this + 0x394) as u32, platform::rel(0x8082_E140u32), platform::rel(0x807C_BC2Cu32));
    let global_2 = read_u32(platform::rel(0x807F_CDCCusize));
    let global_3 = read_f32(platform::rel(0x807C_BC38usize));
    let global_4 = read_u32(platform::rel(0x807F_CDD0usize));
    let global_5 = read_f32(0x8042_BB08);
    write_u32(this + 0x5E4, global_2);
    let global_6 = read_f32(platform::rel(0x807C_BC34usize));
    write_u32(this + 0x5E8, global_4);
    let global_7 = read_u32(platform::rel(0x807F_CDD4usize));
    write_u32(this + 0x5EC, global_7);
    write_f32(this + 0x320, global_6);
    write_f32(this + 0x324, global_6);
    write_f32(this + 0x340, fadds(f64::from(global_3), f64::from(global_5)));
    write_f32(this + 0x344, fadds(f64::from(global_3), f64::from(global_5)));
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E3B80` (`d_basesNP`), 96 bytes.
pub unsafe fn step_through_80064f50_806e3b80(this: usize) -> u32 {
    let result = call2(0x8006_4F50, this as u32, 0);
    if result == 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x10) as usize;
        call1(method, (this + 0x394) as u32);
        call1(platform::rel(0x806E_3D80usize), this as u32);
    }
    1
}

/// Calls `0x806E3CE0`.
///
/// # Original (untabled)
/// - Address: `0x806E3C10` (`d_basesNP`), 52 bytes.
pub unsafe fn forward_to_806e3ce0_806e3c10(arg3: u32) -> u32 {
    call1(platform::rel(0x806E_3CE0usize), arg3);
    1
}

/// Calls `0x806E3DE0`.
///
/// # Original (untabled)
/// - Address: `0x806E3C40` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_806e3de0_806e3c40(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x806E_3DE0usize), arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806E4110` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806e4110() {
}

/// Calls `0x806E3EB0`.
///
/// # Original (untabled)
/// - Address: `0x806E4120` (`d_basesNP`), 20 bytes.
pub unsafe fn call_806e3eb0_806e4120(this: usize) -> u32 {
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    let field_774 = read_u16(this + 0x774) as i16 as u32;
    write_u16(this + 0x104, field_104.wrapping_add(field_774) as u16);
    let result = call2(platform::rel(0x806E_3EB0usize), this as u32, field_104);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E4140` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_802dca98_806e4140(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x5F0), platform::rel(0x8066_91D0u32), 0x60, 4);
        call4(0x802D_CA98, arg3.wrapping_add(0x5B4), platform::rel(0x8060_1CD0u32), 0xC, 4);
        call4(0x802D_CA98, arg3.wrapping_add(0x4B4), 0x8016_9D20, 0x40, 4);
        call4(0x802D_CA98, arg3.wrapping_add(0x434), 0x8016_A780, 0x1C, 4);
        call2(0x8016_9D20, arg3.wrapping_add(0x3F4), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x3D4), 0xFFFF_FFFF);
        if arg3 != 0 {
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
/// - Address: `0x806E4220` (`d_basesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_806e4220() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_CEDCusize));
    let global_2 = read_u32(platform::rel(0x807F_CEE8usize));
    let global_3 = read_u32(platform::rel(0x807F_CEE0usize));
    let global_4 = read_u32(platform::rel(0x807F_CEE4usize));
    let global_5 = read_u32(platform::rel(0x807F_CEECusize));
    let global_6 = read_u32(platform::rel(0x807F_CEF0usize));
    let global_7 = read_u32(platform::rel(0x807F_CEF4usize));
    let global_8 = read_u32(platform::rel(0x807F_CEF8usize));
    let global_9 = read_u32(platform::rel(0x807F_CEFCusize));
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
    method_call(platform::rel(0x8082_E140u32), platform::rel(0x807F_CF00u32), platform::rel(0x807F_CEF4u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_E140usize), platform::rel(0x807F_CF18u32));
    write_u32(platform::rel(0x8082_E14Cusize), local_20);
    write_u32(platform::rel(0x8082_E150usize), local_24);
    write_u32(platform::rel(0x8082_E154usize), local_28);
    write_u32(platform::rel(0x8082_E158usize), local_14);
    write_u32(platform::rel(0x8082_E15Cusize), local_18);
    write_u32(platform::rel(0x8082_E160usize), local_1c);
    write_u32(platform::rel(0x8082_E164usize), local_8);
    write_u32(platform::rel(0x8082_E168usize), local_c);
    write_u32(platform::rel(0x8082_E16Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x8082_E140u32), platform::rel(0x806E_4330u32), platform::rel(0x8082_E130u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E4390` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806e4390(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806E4420` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806e4420(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E45F0` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_801c0bd0_806e45f0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_ac, field_b0, field_b4);
    let field_104 = u32::from(read_u16(this + 0x104));
    write_u16(stack, field_104 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x40C) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x40C) as u32, (this + 0xDC) as u32);
    let object_40c = read_u32(this + 0x40C) as usize;
    let method = read_u32(object_40c + 0x14) as usize;
    call1(method, (this + 0x40C) as u32);
    1
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x806E4780` (`d_basesNP`), 160 bytes.
pub unsafe fn call_80600160_806e4780() -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_BC70usize));
    let global_2 = read_f32(platform::rel(0x807C_BC74usize));
    let global_3 = read_f32(platform::rel(0x807C_BC78usize));
    let global_4 = read_f32(platform::rel(0x807C_BC7Cusize));
    let global_5 = read_f32(platform::rel(0x807C_BC64usize));
    let global_6 = read_f32(platform::rel(0x807C_BC80usize));
    let global_7 = read_f32(platform::rel(0x807C_BC84usize));
    write_f32(stack + 0x18, global);
    write_f32(stack + 0x1C, global_2);
    write_f32(platform::rel(0x8082_E180usize), global);
    write_f32(platform::rel(0x8082_E184usize), global_2);
    write_f32(stack + 0x10, global_2);
    write_f32(stack + 0x14, global_3);
    write_f32(platform::rel(0x8082_E188usize), global_2);
    write_f32(platform::rel(0x8082_E18Cusize), global_3);
    write_f32(stack + 8, global_4);
    write_f32(stack + 0xC, global_5);
    write_f32(platform::rel(0x8082_E190usize), global_4);
    write_f32(platform::rel(0x8082_E194usize), global_5);
    write_f32(stack, global_6);
    write_f32(stack + 4, global_7);
    write_f32(platform::rel(0x8082_E198usize), global_6);
    write_f32(platform::rel(0x8082_E19Cusize), global_7);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call(0, platform::rel(0x806E_4820u32), platform::rel(0x8082_E170u32), platform::rel(0x8082_E180u32), platform::rel(0x8083_0000u32), platform::rel(0x807C_BC60u32), global_6, global_5, global_4, global_3, global_2, global);
    result
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x806E4820` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_806e4820() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8082_E180u32), platform::rel(0x8066_8CA0u32), 0x10, 2);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x806E4840` (`d_basesNP`), 132 bytes.
pub unsafe fn create_806e4840() -> u32 {
    let result = call1(0x8016_28C0, 0x500);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807F_D0D8u32));
        call2(0x8006_9020, result.wrapping_add(0x3EC), platform::rel(0x807F_D0D8u32));
        write_u32(result.wrapping_add(0x408) as usize, 0);
        call1(0x8016_A2F0, result.wrapping_add(0x40C));
        call5(0x802D_C9A0, result.wrapping_add(0x418), 0x8007_F7A0, 0x8007_F810, 0xE4, 1);
    }
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E4980` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_801c0bd0_806e4980(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_ac, field_b0, field_b4);
    let field_104 = u32::from(read_u16(this + 0x104));
    write_u16(stack, field_104 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x40C) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x40C) as u32, (this + 0xDC) as u32);
    let object_40c = read_u32(this + 0x40C) as usize;
    let method = read_u32(object_40c + 0x14) as usize;
    call1(method, (this + 0x40C) as u32);
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E4A70` (`d_basesNP`), 148 bytes.
pub unsafe fn step_through_802dca98_806e4a70(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x418), 0x8007_F810, 0xE4, 1);
        call2(0x8016_A340, arg3.wrapping_add(0x40C), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x3EC), 0xFFFF_FFFF);
        if arg3 != 0 {
            call2(0x8006_71B0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x806E4B10` (`d_basesNP`), 116 bytes.
pub unsafe fn call_80600160_806e4b10() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_BC90usize));
    let global_2 = read_f32(platform::rel(0x807C_BC94usize));
    let global_3 = read_f32(platform::rel(0x807C_BC98usize));
    let global_4 = read_f32(platform::rel(0x807C_BC9Cusize));
    write_f32(stack + 8, global);
    write_f32(stack + 0xC, global_2);
    write_f32(platform::rel(0x8082_E1B0usize), global);
    write_f32(platform::rel(0x8082_E1B4usize), global_2);
    write_f32(stack, global_3);
    write_f32(stack + 4, global_4);
    write_f32(platform::rel(0x8082_E1B8usize), global_3);
    write_f32(platform::rel(0x8082_E1BCusize), global_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32, f32) -> u32);
    let result = method_call(0, platform::rel(0x806E_4B90u32), platform::rel(0x8082_E1A0u32), platform::rel(0x8082_E1B0u32), global_3, global_2, global);
    result
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x806E4B90` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_806e4b90() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8082_E1B0u32), platform::rel(0x8066_8CA0u32), 0x10, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x806E4BB0` (`d_basesNP`), 264 bytes.
pub unsafe fn create_806e4bb0() -> u32 {
    let result = call1(0x8016_28C0, 0x590);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807F_D218u32));
        call2(0x8006_9020, result.wrapping_add(0x3D0), platform::rel(0x807F_D218u32));
        write_u32(result.wrapping_add(0x3EC) as usize, 0);
        call1(0x8016_A2F0, result.wrapping_add(0x3F0));
        write_u32(result.wrapping_add(0x3FC) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x400) as usize, 0);
        write_u32(result.wrapping_add(0x404) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x408));
        write_u32(result.wrapping_add(0x3FC) as usize, 0x8032_9518);
        write_u32(result.wrapping_add(0x424) as usize, 0);
        write_u32(result.wrapping_add(0x428) as usize, platform::rel(0x807F_94D8u32));
        write_u32(result.wrapping_add(0x42C) as usize, platform::rel(0x807D_1018u32));
        write_u32(result.wrapping_add(0x430) as usize, platform::rel(0x807F_9508u32));
        write_u32(result.wrapping_add(0x434) as usize, platform::rel(0x807F_9520u32));
        write_u32(result.wrapping_add(0x438) as usize, result.wrapping_add(0x428));
        write_u32(result.wrapping_add(0x43C) as usize, 0);
        call5(0x8015_FC90, result.wrapping_add(0x440), result.wrapping_add(0x42C), result.wrapping_add(0x430), 0x8037_7A04, platform::rel(0x807F_9508u32));
        write_u32(result.wrapping_add(0x428) as usize, platform::rel(0x807F_94A8u32));
        call2(0x8007_F7A0, result.wrapping_add(0x4A0), platform::rel(0x807F_94A8u32));
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E4CC0` (`d_basesNP`), 72 bytes.
pub unsafe fn step_through_80056370_806e4cc0(this: usize, arg4: usize) -> u32 {
    let field_38c = u32::from(read_u8(arg4 + 0x38C));
    if field_38c != 1 {
        return this as u32;
    }
    let field_488 = read_f32(this + 0x488);
    let global = read_f32(platform::rel(0x807C_BCA4usize));
    if field_488 > global {
        let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
        let result = method_call(arg4 as u32, this as u32, 1, this as u32, field_488);
        return result;
    }
    let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
    let result_2 = method_call(arg4 as u32, this as u32, 9, this as u32, field_488);
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E4D10` (`d_basesNP`), 72 bytes.
pub unsafe fn step_through_80056370_806e4d10(this: usize, arg4: usize) -> u32 {
    let field_38c = u32::from(read_u8(arg4 + 0x38C));
    if field_38c != 1 {
        return this as u32;
    }
    let field_488 = read_f32(this + 0x488);
    let global = read_f32(platform::rel(0x807C_BCA4usize));
    if field_488 < global {
        let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
        let result = method_call(arg4 as u32, this as u32, 2, this as u32, field_488);
        return result;
    }
    let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
    let result_2 = method_call(arg4 as u32, this as u32, 0xA, this as u32, field_488);
    result_2
}

/// Computes a result from memory.
///
/// # Original (untabled)
/// - Address: `0x806E4D60` (`d_basesNP`), 28 bytes.
pub unsafe fn query_0_806e4d60(this: usize) -> u32 {
    let field_488 = read_f32(this + 0x488);
    let global = read_f32(platform::rel(0x807C_BCA4usize));
    u32::from(field_488 > global)
}

/// Computes a result from memory.
///
/// # Original (untabled)
/// - Address: `0x806E4D80` (`d_basesNP`), 28 bytes.
pub unsafe fn query_0_806e4d80(this: usize) -> u32 {
    let field_488 = read_f32(this + 0x488);
    let global = read_f32(platform::rel(0x807C_BCA4usize));
    u32::from(field_488 < global)
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E5520` (`d_basesNP`), 96 bytes.
pub unsafe fn step_through_80064f50_806e5520(this: usize) -> u32 {
    let result = call2(0x8006_4F50, this as u32, 0);
    if result == 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x10) as usize;
        call1(method, (this + 0x394) as u32);
        call1(0x8007_FDA0, (this + 0x4A0) as u32);
    }
    1
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x806E5600` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_8007f950_806e5600(arg3: u32) -> u32 {
    call1(0x8007_F950, arg3.wrapping_add(0x4A0));
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806E5630` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806e5630() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806E5640` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806e5640() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806E5650` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806e5650() {
}

/// Calls `0x806E4F30`.
///
/// # Original (untabled)
/// - Address: `0x806E5660` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_806e4f30_806e5660(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x806E_4F30usize), arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806E5670` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806e5670() {
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E56D0` (`d_basesNP`), 172 bytes.
pub unsafe fn step_through_8007f810_806e56d0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x4A0), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x428) != 0 {
            if arg3.wrapping_add(0x428) != 0 {
                if arg3.wrapping_add(0x428) != 0 {
                    if arg3.wrapping_add(0x440) != 0 {
                        call2(0x8015_F9F0, arg3.wrapping_add(0x440), 0);
                    }
                }
            }
        }
        call2(0x8016_5E70, arg3.wrapping_add(0x3FC), 0xFFFF_FFFF);
        call2(0x8016_A340, arg3.wrapping_add(0x3F0), 0xFFFF_FFFF);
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
/// - Address: `0x806E5780` (`d_basesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_806e5780() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_D408usize));
    let global_2 = read_u32(platform::rel(0x807F_D40Cusize));
    let global_3 = read_u32(platform::rel(0x807F_D410usize));
    let global_4 = read_u32(platform::rel(0x807F_D414usize));
    let global_5 = read_u32(platform::rel(0x807F_D418usize));
    let global_6 = read_u32(platform::rel(0x807F_D41Cusize));
    let global_7 = read_u32(platform::rel(0x807F_D420usize));
    let global_8 = read_u32(platform::rel(0x807F_D424usize));
    let global_9 = read_u32(platform::rel(0x807F_D428usize));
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
    method_call(platform::rel(0x8082_E1D0u32), platform::rel(0x807F_D450u32), platform::rel(0x807F_D420u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_E1D0usize), platform::rel(0x807F_D49Cu32));
    write_u32(platform::rel(0x8082_E1DCusize), local_44);
    write_u32(platform::rel(0x8082_E1E0usize), local_48);
    write_u32(platform::rel(0x8082_E1E4usize), local_4c);
    write_u32(platform::rel(0x8082_E1E8usize), local_38);
    write_u32(platform::rel(0x8082_E1ECusize), local_3c);
    write_u32(platform::rel(0x8082_E1F0usize), local_40);
    write_u32(platform::rel(0x8082_E1F4usize), local_2c);
    write_u32(platform::rel(0x8082_E1F8usize), local_30);
    write_u32(platform::rel(0x8082_E1FCusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_E1D0u32), platform::rel(0x806E_5940u32), platform::rel(0x8082_E1C0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x807F_D42Cusize));
    let global_11 = read_u32(platform::rel(0x807F_D430usize));
    let global_12 = read_u32(platform::rel(0x807F_D434usize));
    let global_13 = read_u32(platform::rel(0x807F_D438usize));
    let global_14 = read_u32(platform::rel(0x807F_D43Cusize));
    let global_15 = read_u32(platform::rel(0x807F_D440usize));
    let global_16 = read_u32(platform::rel(0x807F_D444usize));
    let global_17 = read_u32(platform::rel(0x807F_D448usize));
    let global_18 = read_u32(platform::rel(0x807F_D44Cusize));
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
    method_call(platform::rel(0x8082_E210u32), platform::rel(0x807F_D474u32), platform::rel(0x807F_D444u32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_E210usize), platform::rel(0x807F_D49Cu32));
    write_u32(platform::rel(0x8082_E21Cusize), local_20);
    write_u32(platform::rel(0x8082_E220usize), local_24);
    write_u32(platform::rel(0x8082_E224usize), local_28);
    write_u32(platform::rel(0x8082_E228usize), local_14);
    write_u32(platform::rel(0x8082_E22Cusize), local_18);
    write_u32(platform::rel(0x8082_E230usize), local_1c);
    write_u32(platform::rel(0x8082_E234usize), global_10);
    write_u32(platform::rel(0x8082_E238usize), local_c);
    write_u32(platform::rel(0x8082_E23Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8082_E210u32), platform::rel(0x806E_5940u32), platform::rel(0x8082_E200u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E59A0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806e59a0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806E5A30` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806e5a30(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E5B50` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_80056370_806e5b50(this: usize, arg4: usize) -> u32 {
    let field_38c = u32::from(read_u8(arg4 + 0x38C));
    if field_38c != 1 {
        return this as u32;
    }
    let field_593 = u32::from(read_u8(this + 0x593));
    if field_593 == 0 {
        return this as u32;
    }
    let field_57c = read_f32(this + 0x57C);
    let global = read_f32(platform::rel(0x807C_BD20usize));
    if field_57c > global {
        let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
        let result = method_call(arg4 as u32, this as u32, 1, this as u32, field_57c);
        return result;
    }
    let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
    let result_2 = method_call(arg4 as u32, this as u32, 9, this as u32, field_57c);
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E5BB0` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_80056370_806e5bb0(this: usize, arg4: usize) -> u32 {
    let field_38c = u32::from(read_u8(arg4 + 0x38C));
    if field_38c != 1 {
        return this as u32;
    }
    let field_593 = u32::from(read_u8(this + 0x593));
    if field_593 == 0 {
        return this as u32;
    }
    let field_57c = read_f32(this + 0x57C);
    let global = read_f32(platform::rel(0x807C_BD20usize));
    if field_57c < global {
        let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
        let result = method_call(arg4 as u32, this as u32, 2, this as u32, field_57c);
        return result;
    }
    let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
    let result_2 = method_call(arg4 as u32, this as u32, 0xA, this as u32, field_57c);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E5C10` (`d_basesNP`), 144 bytes.
pub unsafe fn step_through_80056370_806e5c10(this: usize, arg4: usize, arg5: u32) -> u32 {
    let field_38c = u32::from(read_u8(arg4 + 0x38C));
    if field_38c != 1 {
        return this as u32;
    }
    let field_593 = u32::from(read_u8(this + 0x593));
    if field_593 == 1 {
        return this as u32;
    }
    if arg5 != 0 {
        let field_57c = read_f32(this + 0x57C);
        let global = read_f32(platform::rel(0x807C_BD20usize));
        if field_57c > global {
            let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
            let result = method_call(arg4 as u32, this as u32, 6, this as u32, field_57c);
            return result;
        }
        let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
        let result_2 = method_call(arg4 as u32, this as u32, 0xC, this as u32, field_57c);
        return result_2;
    }
    let field_57c_2 = read_f32(this + 0x57C);
    let global_2 = read_f32(platform::rel(0x807C_BD20usize));
    if field_57c_2 < global_2 {
        let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
        let result_3 = method_call(arg4 as u32, this as u32, 5, this as u32, field_57c_2);
        return result_3;
    }
    let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
    let result_4 = method_call(arg4 as u32, this as u32, 0xB, this as u32, field_57c_2);
    result_4
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E6170` (`d_basesNP`), 324 bytes.
pub unsafe fn step_through_806e5df0_806e6170(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4 = read_u32(this + 4);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x560, field_ac);
    let field_7f8342b8 = read_u16(((field_4.rotate_left(29) & 2).wrapping_add(platform::rel(0x807C_BD48u32))) as usize) as i16 as u32;
    let field_7f834320 = read_u32(((field_4.rotate_left(4) & 0x30).wrapping_add(platform::rel(0x807C_BCE0u32))) as usize);
    write_f32(this + 0x564, field_b0);
    let field_7f83431c = read_u32(((field_4.rotate_left(4) & 0x30).wrapping_add(platform::rel(0x807C_BCE4u32))) as usize);
    write_f32(this + 0x568, field_b4);
    write_u32(this + 0x468, 0);
    write_u32(this + 0x580, (field_4.rotate_left(4) & 0x30).wrapping_add(platform::rel(0x807C_BCD8u32)));
    write_u16(this + 0x590, field_7f8342b8 as u16);
    let method_call = platform::guest_fn!(platform::rel(0x806E_5DF0usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(this as u32, field_7f834320, field_7f83431c, 0, field_b0, field_ac);
    let field_7f834328 = read_f32(((field_4.rotate_left(4) & 0x30).wrapping_add(platform::rel(0x807C_BCD8u32))) as usize);
    let field_7f834324 = read_f32(((field_4.rotate_left(4) & 0x30).wrapping_add(platform::rel(0x807C_BCDCu32))) as usize);
    let method_call = platform::guest_fn!(platform::rel(0x806E_5FC0usize), fn(u32, f32, f32) -> u32);
    method_call(this as u32, field_7f834328, field_7f834324);
    write_u8(this + 0x592, (field_4 >> 24) as u8);
    let result_3 = call1(platform::rel(0x806E_5D60usize), this as u32);
    if result_3 == 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394 + 0x18) as usize;
        call2(method_2, (this + 0x394) as u32, platform::rel(0x8082_E250u32));
    } else {
        call3(platform::rel(0x806E_5DC0usize), this as u32, result_3, stack as u32);
        let local_8 = read_u32(stack);
        let method_call = platform::guest_fn!(platform::rel(0x806E_5FE0usize), fn(u32, u32, f32, f32) -> u32);
        method_call(this as u32, local_8, field_7f834328, field_7f834324);
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394_2 + 0x18) as usize;
        call2(method, (this + 0x394) as u32, platform::rel(0x8082_E290u32));
    }
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E62C0` (`d_basesNP`), 100 bytes.
pub unsafe fn step_through_80064f50_806e62c0(this: usize) -> u32 {
    let field_468 = read_u32(this + 0x468);
    if field_468 != 0 {
        let result = call2(0x8006_4F50, this as u32, 0);
        if result == 0 {
            let object_394 = read_u32(this + 0x394) as usize;
            let method_2 = read_u32(object_394 + 0x10) as usize;
            call1(method_2, (this + 0x394) as u32);
            return 1;
        }
    } else {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394_2 + 0x10) as usize;
        call1(method, (this + 0x394) as u32);
    }
    1
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806E6330` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_0_806e6330(arg3: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg3 as usize, Descriptor::new(arg3.wrapping_add(0x584) as usize));
    call1(member, receiver as u32);
    1
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x806E6360` (`d_basesNP`), 60 bytes.
pub unsafe fn call_8007f950_806e6360(this: usize) -> u32 {
    let field_468 = read_u32(this + 0x468);
    if field_468 != 0 {
        call1(0x8007_F950, (this + 0x46C) as u32);
    }
    1
}

/// Calls `0x800B56E0`.
///
/// # Original (untabled)
/// - Address: `0x806E63A0` (`d_basesNP`), 112 bytes.
pub unsafe fn call_800b56e0_806e63a0(this: usize, value1: f32) -> u32 {
    let field_468 = read_u32(this + 0x468);
    if field_468 == 0 {
        return 1;
    }
    let global = u32::from(read_u8(platform::rel(0x8082_E300usize)));
    let chosen: f32;
    if (global as i8 as u32) == 0 {
        let global_2 = read_f32(platform::rel(0x807C_BD4Cusize));
        let global_3 = read_f32(platform::rel(0x807C_BD50usize));
        write_f32(platform::rel(0x8082_E308usize), global_2);
        write_f32(platform::rel(0x8082_E30Cusize), global_2);
        write_f32(platform::rel(0x8082_E310usize), global_3);
        write_f32(platform::rel(0x8082_E314usize), global_3);
        write_u8(platform::rel(0x8082_E300usize), 1);
        chosen = global_2;
    } else {
        chosen = value1;
    }
    let field_349 = u32::from(read_u8(this + 0x349));
    let method_call = platform::guest_fn!(0x800B_56E0, fn(u32, u32, u32, u32, f32) -> u32);
    let result = method_call((this + 0xAC) as u32, (this + 0x550) as u32, platform::rel(0x8082_E308u32), field_349, chosen);
    result
}

/// Stores 3 fields, starting at `+0x588`.
///
/// # Original (untabled)
/// - Address: `0x806E6410` (`d_basesNP`), 32 bytes.
pub unsafe fn copy_into_588_806e6410(this: usize) {
    let global = read_u32(platform::rel(0x807F_D558usize));
    let global_2 = read_u32(platform::rel(0x807F_D55Cusize));
    write_u32(this + 0x588, global_2);
    write_u32(this + 0x584, global);
    let global_3 = read_u32(platform::rel(0x807F_D560usize));
    write_u32(this + 0x58C, global_3);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806E6430` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806e6430() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806E6440` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806e6440() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806E6520` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806e6520() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806E6690` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806e6690() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E6780` (`d_basesNP`), 144 bytes.
pub unsafe fn step_through_8007f810_806e6780(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x46C), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x430) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x430), 0);
        }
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
/// - Address: `0x806E6AF0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806e6af0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806E6B80` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806e6b80(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E6CF0` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_80056370_806e6cf0(this: usize, arg4: usize) -> u32 {
    let field_38c = u32::from(read_u8(arg4 + 0x38C));
    if field_38c != 1 {
        return this as u32;
    }
    let field_471 = u32::from(read_u8(this + 0x471));
    if field_471 == 0 {
        return this as u32;
    }
    let field_45c = read_f32(this + 0x45C);
    let global = read_f32(platform::rel(0x807C_BD58usize));
    if field_45c > global {
        let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
        let result = method_call(arg4 as u32, this as u32, 1, this as u32, field_45c);
        return result;
    }
    let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
    let result_2 = method_call(arg4 as u32, this as u32, 9, this as u32, field_45c);
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E6D50` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_80056370_806e6d50(this: usize, arg4: usize) -> u32 {
    let field_38c = u32::from(read_u8(arg4 + 0x38C));
    if field_38c != 1 {
        return this as u32;
    }
    let field_471 = u32::from(read_u8(this + 0x471));
    if field_471 == 0 {
        return this as u32;
    }
    let field_45c = read_f32(this + 0x45C);
    let global = read_f32(platform::rel(0x807C_BD58usize));
    if field_45c < global {
        let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
        let result = method_call(arg4 as u32, this as u32, 2, this as u32, field_45c);
        return result;
    }
    let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
    let result_2 = method_call(arg4 as u32, this as u32, 0xA, this as u32, field_45c);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E6DB0` (`d_basesNP`), 144 bytes.
pub unsafe fn step_through_80056370_806e6db0(this: usize, arg4: usize, arg5: u32) -> u32 {
    let field_38c = u32::from(read_u8(arg4 + 0x38C));
    if field_38c != 1 {
        return this as u32;
    }
    let field_471 = u32::from(read_u8(this + 0x471));
    if field_471 == 1 {
        return this as u32;
    }
    if arg5 != 0 {
        let field_45c = read_f32(this + 0x45C);
        let global = read_f32(platform::rel(0x807C_BD58usize));
        if field_45c > global {
            let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
            let result = method_call(arg4 as u32, this as u32, 6, this as u32, field_45c);
            return result;
        }
        let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
        let result_2 = method_call(arg4 as u32, this as u32, 0xC, this as u32, field_45c);
        return result_2;
    }
    let field_45c_2 = read_f32(this + 0x45C);
    let global_2 = read_f32(platform::rel(0x807C_BD58usize));
    if field_45c_2 < global_2 {
        let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
        let result_3 = method_call(arg4 as u32, this as u32, 5, this as u32, field_45c_2);
        return result_3;
    }
    let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
    let result_4 = method_call(arg4 as u32, this as u32, 0xB, this as u32, field_45c_2);
    result_4
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E72F0` (`d_basesNP`), 96 bytes.
pub unsafe fn step_through_80064f50_806e72f0(this: usize) -> u32 {
    let result = call2(0x8006_4F50, this as u32, 0);
    if result == 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x10) as usize;
        call1(method, (this + 0x394) as u32);
        call1(0x8007_FDA0, (this + 0x474) as u32);
    }
    1
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x806E73D0` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_8007f950_806e73d0(arg3: u32) -> u32 {
    call1(0x8007_F950, arg3.wrapping_add(0x474));
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806E7400` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806e7400() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806E7410` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806e7410() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806E7420` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806e7420() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806E7430` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806e7430() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806E7440` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806e7440() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E7490` (`d_basesNP`), 160 bytes.
pub unsafe fn step_through_8007f810_806e7490(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x474), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x3FC) != 0 {
            if arg3.wrapping_add(0x3FC) != 0 {
                if arg3.wrapping_add(0x3FC) != 0 {
                    if arg3.wrapping_add(0x414) != 0 {
                        call2(0x8015_F9F0, arg3.wrapping_add(0x414), 0);
                    }
                }
            }
        }
        call2(0x8016_A340, arg3.wrapping_add(0x3F0), 0xFFFF_FFFF);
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
/// - Address: `0x806E7750` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806e7750(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806E77E0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806e77e0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E79B0` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_801c0bd0_806e79b0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_ac, field_b0, field_b4);
    let field_104 = u32::from(read_u16(this + 0x104));
    write_u16(stack, field_104 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x40C) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x40C) as u32, (this + 0xDC) as u32);
    let object_40c = read_u32(this + 0x40C) as usize;
    let method = read_u32(object_40c + 0x14) as usize;
    call1(method, (this + 0x40C) as u32);
    1
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x806E7B40` (`d_basesNP`), 256 bytes.
pub unsafe fn call_80600160_806e7b40() -> u32 {
    // The original's frame of 0x60 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_BD90usize));
    let global_2 = read_f32(platform::rel(0x807C_BDA0usize));
    let global_3 = read_f32(platform::rel(0x807C_BDA8usize));
    let global_4 = read_f32(platform::rel(0x807C_BD98usize));
    let global_5 = read_f32(platform::rel(0x807C_BD9Cusize));
    let global_6 = read_f32(platform::rel(0x807C_BDA4usize));
    let global_7 = read_f32(platform::rel(0x807C_BDACusize));
    write_f32(stack + 0x48, global_4);
    write_f32(stack + 0x4C, global_5);
    write_f32(platform::rel(0x8082_E3A8usize), global_4);
    write_f32(platform::rel(0x8082_E3ACusize), global_5);
    write_f32(stack + 0x40, global_5);
    write_f32(stack + 0x44, global_4);
    write_f32(platform::rel(0x8082_E3B0usize), global_5);
    write_f32(platform::rel(0x8082_E3B4usize), global_4);
    write_f32(stack + 0x38, global);
    write_f32(stack + 0x3C, global_2);
    write_f32(platform::rel(0x8082_E3B8usize), global);
    write_f32(platform::rel(0x8082_E3BCusize), global_2);
    write_f32(stack + 0x30, global_6);
    write_f32(stack + 0x34, global_3);
    write_f32(platform::rel(0x8082_E3C0usize), global_6);
    write_f32(platform::rel(0x8082_E3C4usize), global_3);
    write_f32(stack + 0x28, global_3);
    write_f32(stack + 0x2C, global_6);
    write_f32(platform::rel(0x8082_E3C8usize), global_3);
    write_f32(platform::rel(0x8082_E3CCusize), global_6);
    write_f32(stack + 0x20, global_2);
    write_f32(stack + 0x24, global);
    write_f32(platform::rel(0x8082_E3D0usize), global_2);
    write_f32(platform::rel(0x8082_E3D4usize), global);
    write_f32(stack + 0x18, global_7);
    write_f32(stack + 0x1C, global_2);
    write_f32(platform::rel(0x8082_E3D8usize), global_7);
    write_f32(platform::rel(0x8082_E3DCusize), global_2);
    write_f32(stack + 0x10, global);
    write_f32(stack + 0x14, global_3);
    write_f32(platform::rel(0x8082_E3E0usize), global);
    write_f32(platform::rel(0x8082_E3E4usize), global_3);
    write_f32(stack + 8, global_3);
    write_f32(stack + 0xC, global);
    write_f32(platform::rel(0x8082_E3E8usize), global_3);
    write_f32(platform::rel(0x8082_E3ECusize), global);
    write_f32(stack, global_2);
    write_f32(stack + 4, global_7);
    write_f32(platform::rel(0x8082_E3F0usize), global_2);
    write_f32(platform::rel(0x8082_E3F4usize), global_7);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call(0, platform::rel(0x806E_7C40u32), platform::rel(0x8082_E398u32), platform::rel(0x8082_E3A8u32), platform::rel(0x8083_0000u32), platform::rel(0x807C_BD88u32), global_3, global_6, global_2, global, global_5, global_4);
    result
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x806E7C40` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_806e7c40() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8082_E3A8u32), platform::rel(0x8066_8CA0u32), 0x10, 5);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x806E7C60` (`d_basesNP`), 156 bytes.
pub unsafe fn create_806e7c60() -> u32 {
    let result = call1(0x8016_28C0, 0x6F0);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807F_DC28u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x807F_DC28u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
        call1(0x8007_F7A0, result.wrapping_add(0x5AC));
        call1(0x8016_A740, result.wrapping_add(0x6B4));
        write_u32(result.wrapping_add(0x6D0) as usize, 0x8031_7860);
        let global = read_f32(platform::rel(0x807C_BDBCusize));
        write_f32(result.wrapping_add(0x6E0) as usize, global);
        write_u32(result.wrapping_add(0x6E4) as usize, 0);
        write_u32(result.wrapping_add(0x6E8) as usize, 0);
    }
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E7D00` (`d_basesNP`), 300 bytes.
pub unsafe fn step_through_806e8140_806e7d00(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    let field_b4 = read_f32(this + 0xB4);
    write_u32(this + 0x6A4, field_4 & 0xF);
    write_f32(this + 0x6B0, field_b4);
    call1(platform::rel(0x806E_8140usize), this as u32);
    let object_6d0 = read_u32(this + 0x6D0) as usize;
    let method = read_u32(object_6d0 + 8) as usize;
    call3(method, (this + 0x6D0) as u32, (this + 0x6B4) as u32, 2);
    let global = read_f32(platform::rel(0x807C_BDBCusize));
    let global_2 = read_f32(platform::rel(0x807C_BDE4usize));
    write_f32(this + 0xD0, global);
    write_f32(this + 0xD4, global_2);
    write_f32(this + 0xD8, global);
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32) -> u32);
    method_call((this + 0x148) as u32, this as u32, platform::rel(0x807C_BDC0u32), global);
    call1(0x8008_C330, (this + 0x148) as u32);
    write_u32(this + 0x584, 0);
    write_u32(this + 0x588, 0);
    write_u32(this + 0x58C, 0);
    write_u32(this + 0x590, 0);
    write_u32(this + 0x594, 0);
    write_u32(this + 0x598, 0x0001_0000);
    write_u32(this + 0x59C, 1);
    write_u32(this + 0x5A0, 0x3000);
    write_u32(this + 0x5A4, 0xD000);
    write_u32(this + 0x5A8, 0x8000);
    let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call((this + 0x1EC) as u32, this as u32, (this + 0x584) as u32, (this + 0x590) as u32, (this + 0x59C) as u32, 0xD000, 0x3000, 0x0001_0000);
    write_u8(this + 0x36D, 1);
    write_u32(this + 0x6AC, 0);
    call2(platform::rel(0x806E_89A0usize), this as u32, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0xD4) as usize;
    call2(method_2, this as u32, platform::rel(0x8082_E408u32));
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E7E30` (`d_basesNP`), 120 bytes.
pub unsafe fn step_through_806e81f0_806e7e30(this: usize) -> u32 {
    let field_69c = read_u32(this + 0x69C);
    if field_69c != 0 {
        write_u32(this + 0x69C, field_69c.wrapping_sub(1));
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call2(method, (this + 0x394) as u32, field_69c);
    call1(platform::rel(0x806E_81F0usize), this as u32);
    let field_6a4 = read_u32(this + 0x6A4);
    if field_6a4 == 0 {
        call2(0x8006_4F50, this as u32, 0);
    }
    write_u32(this + 0x6A8, 0);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E7EB0` (`d_basesNP`), 64 bytes.
pub unsafe fn step_through_806e7ff0_806e7eb0(arg3: u32) -> u32 {
    call1(platform::rel(0x806E_7FF0usize), arg3);
    let result_2 = call1(0x8006_4540, arg3);
    (0u32.wrapping_sub(result_2) | result_2) >> 31
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E8260` (`d_basesNP`), 224 bytes.
pub unsafe fn step_through_800542c0_806e8260(this: usize, arg4: usize) -> u32 {
    let field_38c = u32::from(read_u8(arg4 + 0x38C));
    if field_38c != 1 {
        if field_38c != 2 {
            let chosen: u32;
            if field_38c == 3 {
                let field_8 = u32::from(read_u16(arg4 + 8));
                if field_8.wrapping_add(0xFFB8) & 0xFFFF > 2 {
                    if field_8 != 0x1F1 {
                        return this as u32;
                    }
                }
                let object_394 = read_u32(this + 0x394) as usize;
                let method_2 = read_u32(object_394 + 0x28) as usize;
                let result = call3(method_2, (this + 0x394) as u32, field_8.wrapping_add(0x0001_0000), field_8);
                let vtable = read_u32(result as usize) as usize;
                let method = read_u32(vtable + 0x14) as usize;
                let result_2 = call2(method, result, platform::rel(0x8082_E448u32));
                let chosen_2: u32;
                if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
                    let object_60 = read_u32(this + 0x60) as usize;
                    let method_3 = read_u32(object_60 + 0xD4) as usize;
                    let result_3 = call2(method_3, this as u32, platform::rel(0x8082_E4C8u32));
                    chosen_2 = result_3;
                } else {
                    chosen_2 = result_2;
                }
                chosen = chosen_2;
            } else {
                chosen = this as u32;
            }
            return chosen;
        }
    }
    if (arg4 as u32) != 0 {
        let field_274 = read_u32(arg4 + 0x274);
        if field_274 & 0x3C00_0000 != 0 {
            let result_4 = call3(0x8005_42C0, arg4 as u32, this as u32, 0x1E);
            return result_4;
        }
    }
    this as u32
}

/// Stores to `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x806E8460` (`d_basesNP`), 36 bytes.
pub unsafe fn set_e8_806e8460(this: usize, arg4: usize) {
    let field_38c = u32::from(read_u8(arg4 + 0x38C));
    if field_38c != 1 {
        if field_38c != 2 {
            return;
        }
    }
    let field_e8 = read_f32(this + 0xE8);
    write_f32(this + 0xE8, -field_e8);
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E8600` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_virtual_806e8600(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x8082_E408u32));
    let chosen: u32;
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
        let field_ec = read_f32(this + 0xEC);
        let global = read_f32(platform::rel(0x807C_BDBCusize));
        if field_ec <= global {
            let global_2 = read_f32(platform::rel(0x807C_BDF8usize));
            write_f32(this + 0xEC, global_2);
        }
        chosen = platform::rel(0x807D_0000u32);
    } else {
        chosen = result_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E8690` (`d_basesNP`), 156 bytes.
pub unsafe fn step_through_virtual_806e8690(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x8082_E408u32));
    let chosen: u32;
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
        let field_ec = read_f32(this + 0xEC);
        let global = read_f32(platform::rel(0x807C_BDBCusize));
        if field_ec <= global {
            let field_69c = read_u32(this + 0x69C);
            if field_69c == 0 {
                let global_2 = read_f32(platform::rel(0x807C_BDF8usize));
                write_f32(this + 0xEC, global_2);
                write_u32(this + 0x69C, 0x46);
            }
        }
        chosen = platform::rel(0x807D_0000u32);
    } else {
        chosen = result_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E8730` (`d_basesNP`), 80 bytes.
pub unsafe fn step_through_8007f950_806e8730(this: usize, arg4: u32) -> u32 {
    call1(0x8007_F950, (this + 0x5AC) as u32);
    write_u32(this + 0x6AC, 0);
    let result_2 = call2(0x8009_7C40, this as u32, arg4);
    result_2
}

/// Stores 7 fields, starting at `+0x114`.
///
/// # Original (untabled)
/// - Address: `0x806E88B0` (`d_basesNP`), 212 bytes.
pub unsafe fn copy_into_114_806e88b0(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x807C_BDF4usize));
    let global_2 = read_f32(0x8042_C1C0);
    let global_3 = read_f32(0x8042_C1B8);
    let field_f8 = read_f32(this + 0xF8);
    write_f32(this + 0x114, (f64::from(global) * f64::from(global_3)) as f32);
    if field_f8 < (f64::from(global) * f64::from(global_2)) as f32 {
        write_f32(this + 0xF8, (f64::from(global) * f64::from(global_2)) as f32);
    } else {
        let global_4 = read_f32(0x8042_C1BC);
        if field_f8 > (f64::from(global) * f64::from(global_4)) as f32 {
            write_f32(this + 0xF8, (f64::from(global) * f64::from(global_4)) as f32);
        }
    }
    let global_5 = read_f32(platform::rel(0x807C_BDF4usize));
    let global_6 = read_f32(0x8042_C1C0);
    let field_118 = read_f32(this + 0x118);
    if field_118 < (f64::from(global_5) * f64::from(global_6)) as f32 {
        write_f32(this + 0x118, (f64::from(global_5) * f64::from(global_6)) as f32);
    } else {
        let global_7 = read_f32(0x8042_C1BC);
        if field_118 > (f64::from(global_5) * f64::from(global_7)) as f32 {
            write_f32(this + 0x118, (f64::from(global_5) * f64::from(global_7)) as f32);
        }
    }
    let global_8 = read_f32(platform::rel(0x807C_BDF4usize));
    let global_9 = read_f32(0x8042_C1C0);
    let field_ec = read_f32(this + 0xEC);
    if field_ec < (f64::from(global_8) * f64::from(global_9)) as f32 {
        write_f32(this + 0xEC, (f64::from(global_8) * f64::from(global_9)) as f32);
        return global_8;
    }
    let global_10 = read_f32(0x8042_C1BC);
    if !(field_ec > (f64::from(global_8) * f64::from(global_10)) as f32) {
        return global_8;
    }
    write_f32(this + 0xEC, (f64::from(global_8) * f64::from(global_10)) as f32);
    global_8
}

/// Stores 6 fields, starting at `+0x694`.
///
/// # Original (untabled)
/// - Address: `0x806E8BF0` (`d_basesNP`), 52 bytes.
pub unsafe fn copy_into_694_806e8bf0(this: usize) -> f32 {
    write_u32(this + 0x694, 1);
    let global = read_f32(platform::rel(0x807C_BDBCusize));
    let global_2 = read_f32(platform::rel(0x807C_BE04usize));
    let global_3 = read_f32(platform::rel(0x807C_BE08usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_f32(this + 0x114, global_2);
    write_f32(this + 0xF8, global_3);
    global_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806E8C30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806e8c30() {
}

/// Calls `0x80065CB0`.
///
/// # Original (untabled)
/// - Address: `0x806E90A0` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80065cb0_806e90a0(this: usize) -> u32 {
    let field_67c = read_u32(this + 0x67C);
    let field_590 = read_u32(this + 0x590);
    let field_59c = read_u32(this + 0x59C);
    write_u32(this + 0x590, field_590 & 0xFF6F_FFFF);
    write_u32(this + 0x59C, field_59c & 0xFF6F_FFFF);
    write_u32(this + 0x67C, field_67c & 0xFFFF_EFFF);
    write_u8(this + 0x284, 0xFF);
    write_u8(this + 0x175, 0);
    let result = call6(0x8006_5CB0, this as u32, 0xFFFF_FFFF, field_67c & 0xFFFF_EFFF, field_59c & 0xFF6F_FFFF, field_590 & 0xFF6F_FFFF, 0xFF6F_FFFF);
    result
}

/// Calls `0x806E90A0`.
///
/// # Original (untabled)
/// - Address: `0x806E92D0` (`d_basesNP`), 20 bytes.
pub unsafe fn forward_to_806e90a0_806e92d0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x806E_90A0usize), arg3);
    result
}

/// Calls `0x806E90E0`.
///
/// # Original (untabled)
/// - Address: `0x806E92E0` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_806e90e0_806e92e0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x806E_90E0usize), arg3);
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E92F0` (`d_basesNP`), 624 bytes.
pub unsafe fn step_through_80162d00_806e92f0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let field_368 = read_u32(this + 0x368);
    let result = call1(0x8016_2D00, field_368);
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack + 4, field_ac);
    let global = read_f32(platform::rel(0x807C_BDBCusize));
    write_f32(stack + 8, field_b0);
    write_f32(stack + 0xC, field_b4);
    let chosen: f32;
    if result != 0 {
        let field_348 = u32::from(read_u8(this + 0x348));
        let object_60 = read_u32(result.wrapping_add(0x60) as usize) as usize;
        let field_ac_2 = read_f32(result.wrapping_add(0xAC) as usize);
        let field_7f8341e0 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x807C_BE20u32))) as usize);
        let field_e8 = read_f32(result.wrapping_add(0xE8) as usize);
        let field_b0_2 = read_f32(result.wrapping_add(0xB0) as usize);
        let field_b4_2 = read_f32(result.wrapping_add(0xB4) as usize);
        let method = read_u32(object_60 + 0x6C) as usize;
        write_f32(stack + 4, field_ac_2);
        write_f32(stack + 8, field_b0_2);
        write_f32(stack + 0xC, field_b4_2);
        let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32, f32, f32) -> u32);
        let result_2 = method_call(result, platform::rel(0x807C_BE20u32), field_b0_2, field_ac_2, field_e8, field_7f8341e0);
        let field_0 = u32::from(read_u8(result_2 as usize));
        write_u8(this + 0x38D, field_0 as u8);
        chosen = fadds(f64::from(field_7f8341e0), f64::from(field_e8));
    } else {
        chosen = global;
    }
    let global_2 = read_f32(platform::rel(0x807C_BDFCusize));
    let field_b0_3 = read_f32(this + 0xB0);
    let field_6b0 = read_f32(this + 0x6B0);
    write_f32(this + 0xB4, field_6b0);
    let global_3 = read_f32(platform::rel(0x807C_BDBCusize));
    let global_4 = read_f32(platform::rel(0x807C_BE20usize));
    write_f32(this + 0xB0, fadds(f64::from(field_b0_3), f64::from(global_2)));
    write_f32(this + 0xE8, chosen);
    write_f32(this + 0xEC, global_2);
    write_f32(this + 0xF0, global_3);
    if chosen.abs() < global_4 {
        let field_348_2 = u32::from(read_u8(this + 0x348));
        let field_7f8341e0_2 = read_f32(((field_348_2 << 2).wrapping_add(platform::rel(0x807C_BE20u32))) as usize);
        write_f32(this + 0xE8, field_7f8341e0_2);
    }
    let field_17c = read_u32(this + 0x17C);
    write_u32(this + 0x17C, field_17c | 0x8000);
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x148) as u32, global_3, fadds(f64::from(field_b0_3), f64::from(global_2)), chosen.abs(), chosen.abs(), global_2);
    let field_584 = read_u32(this + 0x584);
    let field_590 = read_u32(this + 0x590);
    let field_59c = read_u32(this + 0x59C);
    write_u8(this + 0x175, 9);
    write_u32(this + 0x584, field_584 | 0x8000_0000);
    write_u32(this + 0x590, field_590 | 0x8000_0000);
    write_u32(this + 0x59C, field_59c | 0x8000_0000);
    let result_4 = call4(0x8007_2BC0, (this + 0x1EC) as u32, field_590 | 0x8000_0000, field_584 | 0x8000_0000, 9);
    let chosen_2: u32;
    if result_4 != 0 {
        chosen_2 = 1;
    } else {
        chosen_2 = 0;
    }
    let field_274 = read_u32(this + 0x274);
    let result_5 = call2(0x8006_EF40, (this + 0x1EC) as u32, field_274);
    let chosen_3: u32;
    if result_5 != 0 {
        chosen_3 = (chosen_2 | 2) & 0xFF;
    } else {
        chosen_3 = chosen_2;
    }
    let global_5 = read_f32(platform::rel(0x807C_BE00usize));
    write_f32(stack, global_5);
    let result_6 = call2(0x8007_2CB0, (this + 0x1EC) as u32, stack as u32);
    let chosen_4: u32;
    if result_6 != 0 {
        chosen_4 = (chosen_3 | 4) & 0xFF;
    } else {
        chosen_4 = chosen_3;
    }
    let global_6 = read_f32(platform::rel(0x807C_BDFCusize));
    write_f32(stack, global_6);
    let result_7 = call2(0x8007_2CB0, (this + 0x1EC) as u32, stack as u32);
    let chosen_5: u32;
    if result_7 != 0 {
        chosen_5 = (chosen_4 | 8) & 0xFF;
    } else {
        chosen_5 = chosen_4;
    }
    let chosen_6: u32;
    if chosen_5 & 1 != 0 {
        chosen_6 = 1;
    } else {
        chosen_6 = 0;
    }
    let chosen_7: u32;
    if (chosen_5 & 0xFF) & 2 != 0 {
        chosen_7 = chosen_6.wrapping_add(1);
    } else {
        chosen_7 = chosen_6;
    }
    let chosen_8: u32;
    if (chosen_5 & 0xFF) & 4 != 0 {
        chosen_8 = chosen_7.wrapping_add(1);
    } else {
        chosen_8 = chosen_7;
    }
    let chosen_9: u32;
    if (chosen_5 & 0xFF) & 8 != 0 {
        chosen_9 = chosen_8.wrapping_add(1);
    } else {
        chosen_9 = chosen_8;
    }
    if (chosen_9 as i32) >= (2u32 as i32) {
        let global_7 = read_f32(platform::rel(0x807C_BDFCusize));
        let local_10 = read_f32(stack + 8);
        let local_c = read_f32(stack + 4);
        write_f32(this + 0xAC, local_c);
        write_f32(this + 0xB0, fadds(f64::from(global_7), f64::from(local_10)));
        write_u32(this + 0x690, 0x12);
        if result != 0 {
            write_u32(this + 0x5E4, result);
        }
    }
    let field_584_2 = read_u32(this + 0x584);
    let field_590_2 = read_u32(this + 0x590);
    let field_59c_2 = read_u32(this + 0x59C);
    write_u32(this + 0x584, field_584_2 & 0x7FFF_FFFF);
    write_u32(this + 0x590, field_590_2 & 0x7FFF_FFFF);
    write_u32(this + 0x59C, field_59c_2 & 0x7FFF_FFFF);
    field_590_2 & 0x7FFF_FFFF
}

/// Calls `0x80065CB0`.
///
/// # Original (untabled)
/// - Address: `0x806E9560` (`d_basesNP`), 20 bytes.
pub unsafe fn call_80065cb0_806e9560(this: usize) -> u32 {
    write_u8(this + 0x36C, 0);
    write_u8(this + 0x175, 0);
    let result = call1(0x8006_5CB0, this as u32);
    result
}

/// Calls `0x806E90E0`.
///
/// # Original (untabled)
/// - Address: `0x806E9570` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_806e90e0_806e9570(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x806E_90E0usize), arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E9580` (`d_basesNP`), 140 bytes.
pub unsafe fn step_through_8016a780_806e9580(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_A780, arg3.wrapping_add(0x6B4), 0xFFFF_FFFF);
        call2(0x8007_F810, arg3.wrapping_add(0x5AC), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x524), 0xFFFF_FFFF);
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E9610` (`d_basesNP`), 1100 bytes.
pub unsafe fn step_through_8015f7c0_806e9610() -> u32 {
    // The original's frame of 0xf0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 58]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_DEBCusize));
    let global_2 = read_u32(platform::rel(0x807F_DEC0usize));
    let global_3 = read_u32(platform::rel(0x807F_DEC4usize));
    let global_4 = read_u32(platform::rel(0x807F_DEC8usize));
    let global_5 = read_u32(platform::rel(0x807F_DECCusize));
    let global_6 = read_u32(platform::rel(0x807F_DED0usize));
    let global_7 = read_u32(platform::rel(0x807F_DED4usize));
    let global_8 = read_u32(platform::rel(0x807F_DED8usize));
    let global_9 = read_u32(platform::rel(0x807F_DEDCusize));
    write_u32(stack + 0xA0, global);
    write_u32(stack + 0xA4, global_2);
    write_u32(stack + 0xA8, global_3);
    write_u32(stack + 0xAC, global_4);
    write_u32(stack + 0xB0, global_5);
    write_u32(stack + 0xB4, global_6);
    write_u32(stack + 0xB8, global_7);
    write_u32(stack + 0xBC, global_8);
    write_u32(stack + 0xC0, global_9);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_E408u32), platform::rel(0x807F_DF70u32), platform::rel(0x807F_DED4u32), global_8, global_7, global_6, global_5, global_4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    let local_c8 = read_u32(stack + 0xC0);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_bc = read_u32(stack + 0xB4);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_b0 = read_u32(stack + 0xA8);
    write_u32(platform::rel(0x8082_E408usize), platform::rel(0x807F_E044u32));
    write_u32(platform::rel(0x8082_E414usize), local_c0);
    write_u32(platform::rel(0x8082_E418usize), local_c4);
    write_u32(platform::rel(0x8082_E41Cusize), local_c8);
    write_u32(platform::rel(0x8082_E420usize), local_b4);
    write_u32(platform::rel(0x8082_E424usize), local_b8);
    write_u32(platform::rel(0x8082_E428usize), local_bc);
    write_u32(platform::rel(0x8082_E42Cusize), local_a8);
    write_u32(platform::rel(0x8082_E430usize), local_ac);
    write_u32(platform::rel(0x8082_E434usize), local_b0);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_E408u32), platform::rel(0x806E_9A60u32), platform::rel(0x8082_E3F8u32), local_ac, local_a8, local_bc, local_b8, local_b4);
    let global_10 = read_u32(platform::rel(0x807F_DEE0usize));
    let global_11 = read_u32(platform::rel(0x807F_DEE4usize));
    let global_12 = read_u32(platform::rel(0x807F_DEE8usize));
    let global_13 = read_u32(platform::rel(0x807F_DEECusize));
    let global_14 = read_u32(platform::rel(0x807F_DEF0usize));
    let global_15 = read_u32(platform::rel(0x807F_DEF4usize));
    let global_16 = read_u32(platform::rel(0x807F_DEF8usize));
    let global_17 = read_u32(platform::rel(0x807F_DEFCusize));
    let global_18 = read_u32(platform::rel(0x807F_DF00usize));
    write_u32(stack + 0x7C, global_10);
    write_u32(stack + 0x80, global_11);
    write_u32(stack + 0x84, global_12);
    write_u32(stack + 0x88, global_13);
    write_u32(stack + 0x8C, global_14);
    write_u32(stack + 0x90, global_15);
    write_u32(stack + 0x94, global_16);
    write_u32(stack + 0x98, global_17);
    write_u32(stack + 0x9C, global_18);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_E448u32), platform::rel(0x807F_DF90u32), platform::rel(0x807F_DEF8u32), global_17, global_16, global_15, global_14, global_13);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    let local_a4 = read_u32(stack + 0x9C);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_98 = read_u32(stack + 0x90);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_8c = read_u32(stack + 0x84);
    write_u32(platform::rel(0x8082_E448usize), platform::rel(0x807F_E044u32));
    write_u32(platform::rel(0x8082_E454usize), local_9c);
    write_u32(platform::rel(0x8082_E458usize), local_a0);
    write_u32(platform::rel(0x8082_E45Cusize), local_a4);
    write_u32(platform::rel(0x8082_E460usize), local_90);
    write_u32(platform::rel(0x8082_E464usize), local_94);
    write_u32(platform::rel(0x8082_E468usize), local_98);
    write_u32(platform::rel(0x8082_E46Cusize), local_84);
    write_u32(platform::rel(0x8082_E470usize), local_88);
    write_u32(platform::rel(0x8082_E474usize), local_8c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_E448u32), platform::rel(0x806E_9A60u32), platform::rel(0x8082_E438u32), local_88, local_84, local_98, local_94, local_90);
    let global_19 = read_u32(platform::rel(0x807F_DF04usize));
    let global_20 = read_u32(platform::rel(0x807F_DF08usize));
    let global_21 = read_u32(platform::rel(0x807F_DF0Cusize));
    let global_22 = read_u32(platform::rel(0x807F_DF10usize));
    let global_23 = read_u32(platform::rel(0x807F_DF14usize));
    let global_24 = read_u32(platform::rel(0x807F_DF18usize));
    let global_25 = read_u32(platform::rel(0x807F_DF1Cusize));
    let global_26 = read_u32(platform::rel(0x807F_DF20usize));
    let global_27 = read_u32(platform::rel(0x807F_DF24usize));
    write_u32(stack + 0x58, global_19);
    write_u32(stack + 0x5C, global_20);
    write_u32(stack + 0x60, global_21);
    write_u32(stack + 0x64, global_22);
    write_u32(stack + 0x68, global_23);
    write_u32(stack + 0x6C, global_24);
    write_u32(stack + 0x70, global_25);
    write_u32(stack + 0x74, global_26);
    write_u32(stack + 0x78, global_27);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_E488u32), platform::rel(0x807F_DFB0u32), platform::rel(0x807F_DF1Cu32), global_26, global_25, global_24, global_23, global_22);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    let local_80 = read_u32(stack + 0x78);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_74 = read_u32(stack + 0x6C);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_68 = read_u32(stack + 0x60);
    write_u32(platform::rel(0x8082_E488usize), platform::rel(0x807F_E044u32));
    write_u32(platform::rel(0x8082_E494usize), local_78);
    write_u32(platform::rel(0x8082_E498usize), local_7c);
    write_u32(platform::rel(0x8082_E49Cusize), local_80);
    write_u32(platform::rel(0x8082_E4A0usize), local_6c);
    write_u32(platform::rel(0x8082_E4A4usize), local_70);
    write_u32(platform::rel(0x8082_E4A8usize), local_74);
    write_u32(platform::rel(0x8082_E4ACusize), local_60);
    write_u32(platform::rel(0x8082_E4B0usize), local_64);
    write_u32(platform::rel(0x8082_E4B4usize), local_68);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_E488u32), platform::rel(0x806E_9A60u32), platform::rel(0x8082_E478u32), local_64, local_60, local_74, local_70, local_6c);
    let global_28 = read_u32(platform::rel(0x807F_DF28usize));
    let global_29 = read_u32(platform::rel(0x807F_DF2Cusize));
    let global_30 = read_u32(platform::rel(0x807F_DF30usize));
    let global_31 = read_u32(platform::rel(0x807F_DF34usize));
    let global_32 = read_u32(platform::rel(0x807F_DF38usize));
    let global_33 = read_u32(platform::rel(0x807F_DF3Cusize));
    let global_34 = read_u32(platform::rel(0x807F_DF40usize));
    let global_35 = read_u32(platform::rel(0x807F_DF44usize));
    let global_36 = read_u32(platform::rel(0x807F_DF48usize));
    write_u32(stack + 0x34, global_28);
    write_u32(stack + 0x38, global_29);
    write_u32(stack + 0x3C, global_30);
    write_u32(stack + 0x40, global_31);
    write_u32(stack + 0x44, global_32);
    write_u32(stack + 0x48, global_33);
    write_u32(stack + 0x4C, global_34);
    write_u32(stack + 0x50, global_35);
    write_u32(stack + 0x54, global_36);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_E4C8u32), platform::rel(0x807F_DFD0u32), platform::rel(0x807F_DF40u32), global_35, global_34, global_33, global_32, global_31);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    let local_5c = read_u32(stack + 0x54);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_50 = read_u32(stack + 0x48);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_44 = read_u32(stack + 0x3C);
    write_u32(platform::rel(0x8082_E4C8usize), platform::rel(0x807F_E044u32));
    write_u32(platform::rel(0x8082_E4D4usize), local_54);
    write_u32(platform::rel(0x8082_E4D8usize), local_58);
    write_u32(platform::rel(0x8082_E4DCusize), local_5c);
    write_u32(platform::rel(0x8082_E4E0usize), local_48);
    write_u32(platform::rel(0x8082_E4E4usize), local_4c);
    write_u32(platform::rel(0x8082_E4E8usize), local_50);
    write_u32(platform::rel(0x8082_E4ECusize), local_3c);
    write_u32(platform::rel(0x8082_E4F0usize), local_40);
    write_u32(platform::rel(0x8082_E4F4usize), local_44);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_E4C8u32), platform::rel(0x806E_9A60u32), platform::rel(0x8082_E4B8u32), local_40, local_3c, local_50, local_4c, local_48);
    let global_37 = read_u32(platform::rel(0x807F_DF4Cusize));
    let global_38 = read_u32(platform::rel(0x807F_DF50usize));
    let global_39 = read_u32(platform::rel(0x807F_DF54usize));
    let global_40 = read_u32(platform::rel(0x807F_DF58usize));
    let global_41 = read_u32(platform::rel(0x807F_DF5Cusize));
    let global_42 = read_u32(platform::rel(0x807F_DF60usize));
    let global_43 = read_u32(platform::rel(0x807F_DF64usize));
    let global_44 = read_u32(platform::rel(0x807F_DF68usize));
    let global_45 = read_u32(platform::rel(0x807F_DF6Cusize));
    write_u32(stack + 0x10, global_37);
    write_u32(stack + 0x14, global_38);
    write_u32(stack + 0x18, global_39);
    write_u32(stack + 0x1C, global_40);
    write_u32(stack + 0x20, global_41);
    write_u32(stack + 0x24, global_42);
    write_u32(stack + 0x28, global_43);
    write_u32(stack + 0x2C, global_44);
    write_u32(stack + 0x30, global_45);
    let method_call = platform::guest_fn!(platform::rel(0x806E_9B20usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_9 = method_call(platform::rel(0x807F_DF64u32), global_44, global_43, global_42, global_41, global_40, global_39, global_38);
    call2(0x8015_F7C0, platform::rel(0x8082_E504u32), platform::rel(0x807F_DFF0u32));
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    let local_38 = read_u32(stack + 0x30);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_2c = read_u32(stack + 0x24);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_20 = read_u32(stack + 0x18);
    write_u32(platform::rel(0x8082_E510usize), local_30);
    write_u32(platform::rel(0x8082_E514usize), local_34);
    write_u32(platform::rel(0x8082_E518usize), local_38);
    write_u32(platform::rel(0x8082_E51Cusize), local_24);
    write_u32(platform::rel(0x8082_E520usize), local_28);
    write_u32(platform::rel(0x8082_E524usize), local_2c);
    write_u32(platform::rel(0x8082_E528usize), local_18);
    write_u32(platform::rel(0x8082_E52Cusize), local_1c);
    write_u32(platform::rel(0x8082_E530usize), local_20);
    write_u32(platform::rel(0x8082_E504usize), platform::rel(0x807F_E010u32));
    write_u32(platform::rel(0x8082_E534usize), result_9);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_E504u32), platform::rel(0x806E_9AC0u32), platform::rel(0x8082_E4F8u32), platform::rel(0x807F_E010u32), local_1c, local_18, local_2c, local_28);
    let global_46 = read_f32(platform::rel(0x807C_BE28usize));
    let global_47 = read_f32(platform::rel(0x807C_BE2Cusize));
    let global_48 = read_f32(platform::rel(0x807C_BDE4usize));
    let global_49 = read_f32(platform::rel(0x807C_BDBCusize));
    write_f32(platform::rel(0x807F_DBE4usize), global_46);
    write_f32(platform::rel(0x807F_DBE8usize), global_47);
    write_f32(platform::rel(0x807F_DBECusize), global_48);
    write_f32(platform::rel(0x807F_DBF0usize), global_49);
    write_f32(stack + 8, global_46);
    write_f32(stack + 0xC, global_47);
    write_f32(stack, global_48);
    write_f32(stack + 4, global_49);
    platform::rel(0x807F_DBE4u32)
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806E9B30` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_806e9c10_806e9b30(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x806E_9C10usize), field_30);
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
/// - Address: `0x806E9D80` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806e9d80(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806EA2C0` (`d_basesNP`), 112 bytes.
pub unsafe fn step_through_80064f50_806ea2c0(this: usize) -> u32 {
    let result = call2(0x8006_4F50, this as u32, 0);
    if result == 0 {
        let field_104 = read_u16(this + 0x104) as i16 as u32;
        let field_5d0 = read_u16(this + 0x5D0) as i16 as u32;
        write_u16(this + 0x104, field_104.wrapping_add(field_5d0) as u16);
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x10) as usize;
        call2(method, (this + 0x394) as u32, field_104);
        call1(0x8007_FDA0, (this + 0x3FC) as u32);
    }
    1
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x806EA3C0` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_8007f950_806ea3c0(arg3: u32) -> u32 {
    call1(0x8007_F950, arg3.wrapping_add(0x3FC));
    1
}

/// Calls `0x800C1580`.
///
/// # Original (untabled)
/// - Address: `0x806EA3F0` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c1580_806ea3f0(arg3: u32) -> u32 {
    let result = call1(0x800C_1580, arg3.wrapping_add(0x4E0));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806EA400` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806ea400() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806EA4C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806ea4c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806EA4D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806ea4d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806EA5B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806ea5b0() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806EA620` (`d_basesNP`), 244 bytes.
pub unsafe fn step_through_8015f9f0_806ea620(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x4E0) != 0 {
            if arg3.wrapping_add(0x54C) != 0 {
                if arg3.wrapping_add(0x54C) != 0 {
                    if arg3.wrapping_add(0x58C) != 0 {
                        if arg3.wrapping_add(0x58C) != 0 {
                            if arg3.wrapping_add(0x5A4) != 0 {
                                call2(0x8015_F9F0, arg3.wrapping_add(0x5A4), 0);
                            }
                        }
                    }
                    if arg3.wrapping_add(0x550) != 0 {
                        if arg3.wrapping_add(0x550) != 0 {
                            if arg3.wrapping_add(0x568) != 0 {
                                call2(0x8015_F9F0, arg3.wrapping_add(0x568), 0);
                            }
                        }
                    }
                }
            }
            call4(0x802D_CA98, arg3.wrapping_add(0x4E0), platform::rel(0x8060_1D10u32), 8, 7);
        }
        call2(0x8007_F810, arg3.wrapping_add(0x3FC), 0xFFFF_FFFF);
        call2(0x8016_A340, arg3.wrapping_add(0x3F0), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x3D0), 0xFFFF_FFFF);
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806EA720` (`d_basesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_806ea720() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_E198usize));
    let global_2 = read_u32(platform::rel(0x807F_E19Cusize));
    let global_3 = read_u32(platform::rel(0x807F_E1A0usize));
    let global_4 = read_u32(platform::rel(0x807F_E1A4usize));
    let global_5 = read_u32(platform::rel(0x807F_E1A8usize));
    let global_6 = read_u32(platform::rel(0x807F_E1ACusize));
    let global_7 = read_u32(platform::rel(0x807F_E1B0usize));
    let global_8 = read_u32(platform::rel(0x807F_E1B4usize));
    let global_9 = read_u32(platform::rel(0x807F_E1B8usize));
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
    method_call(platform::rel(0x8082_E548u32), platform::rel(0x807F_E204u32), platform::rel(0x807F_E1B0u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_E548usize), platform::rel(0x807F_E270u32));
    write_u32(platform::rel(0x8082_E554usize), local_68);
    write_u32(platform::rel(0x8082_E558usize), local_6c);
    write_u32(platform::rel(0x8082_E55Cusize), local_70);
    write_u32(platform::rel(0x8082_E560usize), local_5c);
    write_u32(platform::rel(0x8082_E564usize), local_60);
    write_u32(platform::rel(0x8082_E568usize), local_64);
    write_u32(platform::rel(0x8082_E56Cusize), local_50);
    write_u32(platform::rel(0x8082_E570usize), local_54);
    write_u32(platform::rel(0x8082_E574usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_E548u32), platform::rel(0x806E_A9A0u32), platform::rel(0x8082_E538u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x807F_E1BCusize));
    let global_11 = read_u32(platform::rel(0x807F_E1C0usize));
    let global_12 = read_u32(platform::rel(0x807F_E1C4usize));
    let global_13 = read_u32(platform::rel(0x807F_E1C8usize));
    let global_14 = read_u32(platform::rel(0x807F_E1CCusize));
    let global_15 = read_u32(platform::rel(0x807F_E1D0usize));
    let global_16 = read_u32(platform::rel(0x807F_E1D4usize));
    let global_17 = read_u32(platform::rel(0x807F_E1D8usize));
    let global_18 = read_u32(platform::rel(0x807F_E1DCusize));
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
    method_call(platform::rel(0x8082_E588u32), platform::rel(0x807F_E228u32), platform::rel(0x807F_E1D4u32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_E588usize), platform::rel(0x807F_E270u32));
    write_u32(platform::rel(0x8082_E594usize), local_44);
    write_u32(platform::rel(0x8082_E598usize), local_48);
    write_u32(platform::rel(0x8082_E59Cusize), local_4c);
    write_u32(platform::rel(0x8082_E5A0usize), local_38);
    write_u32(platform::rel(0x8082_E5A4usize), local_3c);
    write_u32(platform::rel(0x8082_E5A8usize), local_40);
    write_u32(platform::rel(0x8082_E5ACusize), local_2c);
    write_u32(platform::rel(0x8082_E5B0usize), local_30);
    write_u32(platform::rel(0x8082_E5B4usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_E588u32), platform::rel(0x806E_A9A0u32), platform::rel(0x8082_E578u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x807F_E1E0usize));
    let global_20 = read_u32(platform::rel(0x807F_E1E4usize));
    let global_21 = read_u32(platform::rel(0x807F_E1E8usize));
    let global_22 = read_u32(platform::rel(0x807F_E1ECusize));
    let global_23 = read_u32(platform::rel(0x807F_E1F0usize));
    let global_24 = read_u32(platform::rel(0x807F_E1F4usize));
    let global_25 = read_u32(platform::rel(0x807F_E1F8usize));
    let global_26 = read_u32(platform::rel(0x807F_E1FCusize));
    let global_27 = read_u32(platform::rel(0x807F_E200usize));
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
    method_call(platform::rel(0x8082_E5C8u32), platform::rel(0x807F_E24Cu32), platform::rel(0x807F_E1F8u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_E5C8usize), platform::rel(0x807F_E270u32));
    write_u32(platform::rel(0x8082_E5D4usize), local_20);
    write_u32(platform::rel(0x8082_E5D8usize), local_24);
    write_u32(platform::rel(0x8082_E5DCusize), local_28);
    write_u32(platform::rel(0x8082_E5E0usize), local_14);
    write_u32(platform::rel(0x8082_E5E4usize), local_18);
    write_u32(platform::rel(0x8082_E5E8usize), local_1c);
    write_u32(platform::rel(0x8082_E5ECusize), global_19);
    write_u32(platform::rel(0x8082_E5F0usize), local_c);
    write_u32(platform::rel(0x8082_E5F4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8082_E5C8u32), platform::rel(0x806E_A9A0u32), platform::rel(0x8082_E5B8u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806EAA00` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806eaa00(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806EAA90` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806eaa90(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806EB140` (`d_basesNP`), 520 bytes.
pub unsafe fn step_through_806eada0_806eb140(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    call1(platform::rel(0x806E_ADA0usize), this as u32);
    call2(0x8004_37D0, (this + 0xDC) as u32, (this + 0xB4) as u32);
    let global = read_f32(platform::rel(0x807C_BE98usize));
    let global_2 = read_f32(platform::rel(0x807C_BE9Cusize));
    let global_3 = read_f32(platform::rel(0x807C_BEA0usize));
    let global_4 = read_f32(platform::rel(0x807C_BEA4usize));
    write_f32(this + 0x320, global);
    write_f32(this + 0x324, global_2);
    write_f32(this + 0x318, global_3);
    write_f32(this + 0x31C, global_4);
    let global_5 = u32::from(read_u8(platform::rel(0x8082_E6B8usize)));
    if (global_5 as i8 as u32) == 0 {
        let global_6 = read_f32(platform::rel(0x807C_BEA8usize));
        write_f32(platform::rel(0x8082_E6BCusize), global_6);
        write_f32(platform::rel(0x8082_E6C0usize), global);
        write_f32(platform::rel(0x8082_E6C4usize), global);
        write_u8(platform::rel(0x8082_E6B8usize), 1);
    }
    let global_7 = read_f32(platform::rel(0x8082_E6BCusize));
    let global_8 = read_f32(platform::rel(0x8082_E6C0usize));
    let global_9 = read_f32(platform::rel(0x8082_E6C4usize));
    write_u32(this + 0x500, 7);
    write_f32(this + 0x4CC, global_7);
    write_f32(this + 0x4D0, global_8);
    write_f32(this + 0x4D4, global_9);
    write_u32(this + 0x504, 3);
    write_u16(this + 0x4F0, 0);
    write_u16(this + 0x4F2, 0);
    write_u16(this + 0x4F4, 0);
    let method_call = platform::guest_fn!(0x800C_06C0, fn(u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x3D4) as u32, 3, 7, global_8, global_7, global);
    let global_10 = read_f32(platform::rel(0x807C_BEACusize));
    let method_call = platform::guest_fn!(0x800C_0750, fn(u32, u32, f32) -> u32);
    method_call((this + 0x3D4) as u32, (this + 0xAC) as u32, global_10);
    let global_11 = read_f32(platform::rel(0x807C_BEB0usize));
    let global_12 = read_f32(platform::rel(0x807C_BEB4usize));
    let global_13 = read_f32(platform::rel(0x807C_BE98usize));
    write_f32(this + 0xDC, global_11);
    let global_14 = read_f32(0x8042_B7A8);
    let global_15 = u32::from(read_u8(0x8042_9D28));
    write_u8(this + 0x57E, global_15 as u8);
    let method_call = platform::guest_fn!(0x800D_B180, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x534) as u32, this as u32, 0, 1, 0, global_13, global_13, global_14, global_12, -global_12);
    write_u32(this + 0x570, 4);
    call1(0x800D_AE80, (this + 0x534) as u32);
    let global_16 = read_f32(platform::rel(0x807C_BE98usize));
    let global_17 = read_f32(platform::rel(0x807C_BEB8usize));
    let global_18 = read_f32(0x8042_B7A8);
    let global_19 = u32::from(read_u8(0x8042_9D28));
    write_u8(this + 0x5DE, global_19 as u8);
    let global_20 = read_f32(platform::rel(0x807C_BEBCusize));
    let method_call = platform::guest_fn!(0x800D_B180, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x594) as u32, this as u32, 0, 1, 0, global_16, global_16, fadds(f64::from(global_17), f64::from(global_18)), global_17, global_20);
    call1(0x800D_AE80, (this + 0x594) as u32);
    call1(platform::rel(0x806E_B010usize), this as u32);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack, field_ac);
    let global_21 = read_f32(platform::rel(0x807C_BE98usize));
    write_f32(stack + 4, field_b0);
    let method_call = platform::guest_fn!(0x800C_10F0, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x604) as u32, stack as u32, 1, 0, global_21, field_b0);
    let field_4 = read_u32(this + 4);
    write_u32(stack + 8, 0x4330_0000);
    let global_22 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_BEC8usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_BEC8usize) + 4)));
    write_u32(stack + 0xC, field_4 & 0xF);
    let global_23 = read_f32(platform::rel(0x807C_BEC0usize));
    let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    let global_24 = read_f32(platform::rel(0x807C_BEC4usize));
    write_f32(this + 0x6F4, (f64::from(global_23) * f64::from(fsubs(local_10, global_22))) as f32);
    write_f32(this + 0x6F8, (f64::from(global_24) * f64::from((f64::from(global_23) * f64::from(fsubs(local_10, global_22))) as f32)) as f32);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x394) as u32, platform::rel(0x8082_E608u32), (f64::from(global_23) * f64::from(fsubs(local_10, global_22))) as f32, fsubs(local_10, global_22), global_22 as f32);
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806EB350` (`d_basesNP`), 168 bytes.
pub unsafe fn step_through_80064f50_806eb350(this: usize) -> u32 {
    let result = call2(0x8006_4F50, this as u32, 0);
    if result == 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394 + 0x10) as usize;
        call1(method_2, (this + 0x394) as u32);
        call1(platform::rel(0x806E_AF80usize), this as u32);
        let object_534 = read_u32(this + 0x534) as usize;
        let method = read_u32(object_534 + 0xC) as usize;
        call1(method, (this + 0x534) as u32);
        let object_594 = read_u32(this + 0x594) as usize;
        let method_3 = read_u32(object_594 + 0xC) as usize;
        call1(method_3, (this + 0x594) as u32);
        let global = read_f32(platform::rel(0x807C_BEACusize));
        let method_call = platform::guest_fn!(0x800C_0750, fn(u32, u32, f32) -> u32);
        method_call((this + 0x3D4) as u32, (this + 0xAC) as u32, global);
    }
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806EB400` (`d_basesNP`), 204 bytes.
pub unsafe fn step_through_800c07b0_806eb400(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x800C_07B0, (this + 0x3D4) as u32);
    let field_b0 = read_f32(this + 0xB0);
    let global = read_f32(platform::rel(0x807C_BE9Cusize));
    let field_b4 = read_f32(this + 0xB4);
    let field_ac = read_f32(this + 0xAC);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_ac, fadds(f64::from(global), f64::from(field_b0)), field_b4);
    let field_102 = u32::from(read_u16(this + 0x102));
    write_u16(stack, field_102 as u16);
    call2(0x8016_EDD0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x528) as u32, (this + 0x7C) as u32);
    let global_2 = u32::from(read_u8(platform::rel(0x8082_E6C8usize)));
    if (global_2 as i8 as u32) == 0 {
        let global_3 = read_f32(platform::rel(0x807C_BED0usize));
        write_f32(platform::rel(0x8082_E6CCusize), global_3);
        write_f32(platform::rel(0x8082_E6D0usize), global_3);
        write_f32(platform::rel(0x8082_E6D4usize), global_3);
        write_u8(platform::rel(0x8082_E6C8usize), 1);
    }
    call2(0x8016_A150, (this + 0x528) as u32, platform::rel(0x8082_E6CCu32));
    let object_528 = read_u32(this + 0x528) as usize;
    let method = read_u32(object_528 + 0x14) as usize;
    call1(method, (this + 0x528) as u32);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806EB4D0` (`d_basesNP`), 68 bytes.
pub unsafe fn step_through_806eb0e0_806eb4d0(arg3: u32) -> u32 {
    call1(platform::rel(0x806E_B0E0usize), arg3);
    call1(0x800D_AED0, arg3.wrapping_add(0x534));
    call1(0x800D_AED0, arg3.wrapping_add(0x594));
    1
}

/// Calls `0x800C1580`.
///
/// # Original (untabled)
/// - Address: `0x806EB520` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c1580_806eb520(arg3: u32) -> u32 {
    let result = call1(0x800C_1580, arg3.wrapping_add(0x604));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806EB530` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806eb530() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806EB5E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806eb5e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806EB5F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806eb5f0() {
}

/// Stores to `+0x6F0`.
///
/// # Original (untabled)
/// - Address: `0x806EB690` (`d_basesNP`), 12 bytes.
pub unsafe fn set_6f0_806eb690(this: usize) {
    let field_6f8 = read_f32(this + 0x6F8);
    write_f32(this + 0x6F0, field_6f8);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806EB6A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806eb6a0() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806EB9C0` (`d_basesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_806eb9c0() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_E3B0usize));
    let global_2 = read_u32(platform::rel(0x807F_E3B4usize));
    let global_3 = read_u32(platform::rel(0x807F_E3B8usize));
    let global_4 = read_u32(platform::rel(0x807F_E3BCusize));
    let global_5 = read_u32(platform::rel(0x807F_E3C0usize));
    let global_6 = read_u32(platform::rel(0x807F_E3C4usize));
    let global_7 = read_u32(platform::rel(0x807F_E3C8usize));
    let global_8 = read_u32(platform::rel(0x807F_E3CCusize));
    let global_9 = read_u32(platform::rel(0x807F_E3D0usize));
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
    method_call(platform::rel(0x8082_E608u32), platform::rel(0x807F_E41Cu32), platform::rel(0x807F_E3C8u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_E608usize), platform::rel(0x807F_E47Cu32));
    write_u32(platform::rel(0x8082_E614usize), local_68);
    write_u32(platform::rel(0x8082_E618usize), local_6c);
    write_u32(platform::rel(0x8082_E61Cusize), local_70);
    write_u32(platform::rel(0x8082_E620usize), local_5c);
    write_u32(platform::rel(0x8082_E624usize), local_60);
    write_u32(platform::rel(0x8082_E628usize), local_64);
    write_u32(platform::rel(0x8082_E62Cusize), local_50);
    write_u32(platform::rel(0x8082_E630usize), local_54);
    write_u32(platform::rel(0x8082_E634usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_E608u32), platform::rel(0x806E_BC40u32), platform::rel(0x8082_E5F8u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x807F_E3D4usize));
    let global_11 = read_u32(platform::rel(0x807F_E3D8usize));
    let global_12 = read_u32(platform::rel(0x807F_E3DCusize));
    let global_13 = read_u32(platform::rel(0x807F_E3E0usize));
    let global_14 = read_u32(platform::rel(0x807F_E3E4usize));
    let global_15 = read_u32(platform::rel(0x807F_E3E8usize));
    let global_16 = read_u32(platform::rel(0x807F_E3ECusize));
    let global_17 = read_u32(platform::rel(0x807F_E3F0usize));
    let global_18 = read_u32(platform::rel(0x807F_E3F4usize));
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
    method_call(platform::rel(0x8082_E648u32), platform::rel(0x807F_E43Cu32), platform::rel(0x807F_E3ECu32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_E648usize), platform::rel(0x807F_E47Cu32));
    write_u32(platform::rel(0x8082_E654usize), local_44);
    write_u32(platform::rel(0x8082_E658usize), local_48);
    write_u32(platform::rel(0x8082_E65Cusize), local_4c);
    write_u32(platform::rel(0x8082_E660usize), local_38);
    write_u32(platform::rel(0x8082_E664usize), local_3c);
    write_u32(platform::rel(0x8082_E668usize), local_40);
    write_u32(platform::rel(0x8082_E66Cusize), local_2c);
    write_u32(platform::rel(0x8082_E670usize), local_30);
    write_u32(platform::rel(0x8082_E674usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_E648u32), platform::rel(0x806E_BC40u32), platform::rel(0x8082_E638u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x807F_E3F8usize));
    let global_20 = read_u32(platform::rel(0x807F_E3FCusize));
    let global_21 = read_u32(platform::rel(0x807F_E400usize));
    let global_22 = read_u32(platform::rel(0x807F_E404usize));
    let global_23 = read_u32(platform::rel(0x807F_E408usize));
    let global_24 = read_u32(platform::rel(0x807F_E40Cusize));
    let global_25 = read_u32(platform::rel(0x807F_E410usize));
    let global_26 = read_u32(platform::rel(0x807F_E414usize));
    let global_27 = read_u32(platform::rel(0x807F_E418usize));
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
    method_call(platform::rel(0x8082_E688u32), platform::rel(0x807F_E45Cu32), platform::rel(0x807F_E410u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_E688usize), platform::rel(0x807F_E47Cu32));
    write_u32(platform::rel(0x8082_E694usize), local_20);
    write_u32(platform::rel(0x8082_E698usize), local_24);
    write_u32(platform::rel(0x8082_E69Cusize), local_28);
    write_u32(platform::rel(0x8082_E6A0usize), local_14);
    write_u32(platform::rel(0x8082_E6A4usize), local_18);
    write_u32(platform::rel(0x8082_E6A8usize), local_1c);
    write_u32(platform::rel(0x8082_E6ACusize), global_19);
    write_u32(platform::rel(0x8082_E6B0usize), local_c);
    write_u32(platform::rel(0x8082_E6B4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8082_E688u32), platform::rel(0x806E_BC40u32), platform::rel(0x8082_E678u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806EBCA0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806ebca0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806EBD30` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806ebd30(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x806EC170` (`d_basesNP`), 32 bytes.
pub unsafe fn call_slot_1c_806ec170(this: usize) -> u32 {
    let field_17a = u32::from(read_u8(this + 0x17A));
    if field_17a == 0 {
        return this as u32;
    }
    let object_8 = read_u32(this + 8) as usize;
    let method = read_u32(object_8 + 0x1C) as usize;
    let result = call1(method, (this + 8) as u32);
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806ECA50` (`d_basesNP`), 252 bytes.
pub unsafe fn step_through_80239e30_806eca50(this: usize, arg4: u32) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807C_BEE0usize));
    let result = call2(0x8023_9E30, (this + 4) as u32, global);
    write_u32(stack + 0x10, result);
    call6(0x8016_9D90, (this + 8) as u32, (stack + 0x10) as u32, arg4, 0x128, 1, 0);
    call1(0x8006_4BF0, (this + 8) as u32);
    let global_2 = read_u32(platform::rel(0x807C_BEF0usize));
    let result_4 = call2(0x8023_A0B0, (this + 4) as u32, global_2);
    write_u32(stack + 8, result_4);
    write_u32(stack + 0xC, result);
    call5(0x8016_50D0, (this + 0x48) as u32, (stack + 0xC) as u32, (stack + 8) as u32, arg4, 0);
    let result_6 = call2(0x8023_A190, (this + 4) as u32, global);
    write_u32(stack, result_6);
    write_u32(stack + 4, result);
    let result_7 = call6(0x8016_5C30, (this + 0x180) as u32, (stack + 4) as u32, stack as u32, arg4, 0, 1);
    write_u8(this + 0x1B1, 0);
    write_u8(this + 0x1B2, 0);
    write_u16(this + 0x1AE, 0);
    write_u8(this + 0x1B0, 0);
    write_u8(this + 0x1B3, 0);
    result_7
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806ECB50` (`d_basesNP`), 100 bytes.
pub unsafe fn step_through_virtual_806ecb50(this: usize) -> u32 {
    let field_17a = u32::from(read_u8(this + 0x17A));
    let chosen: u32;
    if field_17a != 0 {
        let object_8 = read_u32(this + 8) as usize;
        let method_2 = read_u32(object_8 + 0x1C) as usize;
        let result = call1(method_2, (this + 8) as u32);
        chosen = result;
    } else {
        chosen = this as u32;
    }
    let field_1b2 = u32::from(read_u8(this + 0x1B2));
    let chosen_2: u32;
    if field_1b2 != 0 {
        let object_180 = read_u32(this + 0x180) as usize;
        let method = read_u32(object_180 + 0x14) as usize;
        let result_2 = call1(method, (this + 0x180) as u32);
        chosen_2 = result_2;
    } else {
        chosen_2 = chosen;
    }
    chosen_2
}

/// Runs 31 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806ECBC0` (`d_basesNP`), 752 bytes.
pub unsafe fn step_through_806ec0d0_806ecbc0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let field_17e = u32::from(read_u8(this + 0x17E));
    if field_17e != 0 {
        let global = read_f32(platform::rel(0x807C_BF2Cusize));
        let global_2 = read_f32(platform::rel(0x807C_BF28usize));
        let method_call = platform::guest_fn!(platform::rel(0x806E_C0D0usize), fn(u32, u32, u32, f32, f32) -> u32);
        method_call(this as u32, 2, 1, global, global_2);
        let field_1b1 = u32::from(read_u8(this + 0x1B1));
        if field_1b1 == 1 {
            let global_3 = read_f32(platform::rel(0x807C_BF58usize));
            let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, f32) -> u32);
            method_call((this + 0x48) as u32, global_3);
        } else {
            write_u8(this + 0x17A, 1);
            write_u8(this + 0x1B1, 1);
        }
        let field_1b2 = u32::from(read_u8(this + 0x1B2));
        if field_1b2 == 0 {
            call2(platform::rel(0x806E_C830usize), this as u32, 1);
            write_u8(this + 0x1B2, 1);
        } else {
            if field_1b2 == 2 {
                let method_call = platform::guest_fn!(0x8016_62E0, fn(u32, u32) -> f32);
                let result_4 = method_call((this + 0x180) as u32, 0);
                call2(platform::rel(0x806E_C830usize), this as u32, 1);
                let method_call = platform::guest_fn!(0x8016_62F0, fn(u32, u32, f32) -> u32);
                method_call((this + 0x180) as u32, 0, result_4);
                write_u8(this + 0x1B2, 1);
            }
        }
        let global_4 = read_u32(0x8042_9D5C);
        call2(0x8006_A4B0, (stack + 8) as u32, (this + 0x16C) as u32);
        call4(0x8019_7F00, global_4, 0x234, (stack + 8) as u32, 0);
    }
    let field_1b1_2 = u32::from(read_u8(this + 0x1B1));
    if field_1b1_2 == 1 {
        let result_9 = call1(0x8016_9020, (this + 0x48) as u32);
        if result_9 == 0 {
            let result_10 = call1(platform::rel(0x806E_C930usize), this as u32);
            return result_10;
        }
        let field_17c = u32::from(read_u8(this + 0x17C));
        if field_17c != 0 {
            call1(platform::rel(0x806E_C8B0usize), this as u32);
            let result_12 = call1(platform::rel(0x806E_C930usize), this as u32);
            return result_12;
        }
        let field_1b2_2 = u32::from(read_u8(this + 0x1B2));
        write_u8(this + 0x1B1, 0);
        if field_1b2_2 != 1 {
            let result_13 = call1(platform::rel(0x806E_C930usize), this as u32);
            return result_13;
        }
        call2(platform::rel(0x806E_C830usize), this as u32, 3);
        write_u8(this + 0x1B2, 2);
    } else {
        if field_1b1_2 == 2 {
            let object_ec = read_u32(this + 0xEC) as usize;
            let method = read_u32(object_ec + 0x28) as usize;
            let result_15 = call1(method, (this + 0xEC) as u32);
            let vtable = read_u32(result_15 as usize) as usize;
            let method_2 = read_u32(vtable + 0x10) as usize;
            let result_16 = call2(method_2, result_15, 0x8035_8E50);
            if result_16 != 0 {
                call1(platform::rel(0x806E_C8B0usize), this as u32);
                let result_18 = call1(platform::rel(0x806E_C930usize), this as u32);
                return result_18;
            }
            let field_1ae = u32::from(read_u16(this + 0x1AE));
            write_u16(this + 0x1AE, field_1ae.wrapping_sub(1) as u16);
            if field_1ae.wrapping_sub(1) & 0xFFFF != 0 {
                let result_19 = call1(platform::rel(0x806E_C930usize), this as u32);
                return result_19;
            }
            call1(platform::rel(0x806E_C8B0usize), this as u32);
        } else {
            if field_1b1_2 == 3 {
                let result_21 = call1(0x8016_9020, (this + 0x48) as u32);
                if result_21 == 0 {
                    let result_22 = call1(platform::rel(0x806E_C930usize), this as u32);
                    return result_22;
                }
                let global_5 = read_f32(platform::rel(0x807C_BF2Cusize));
                let global_6 = read_f32(platform::rel(0x807C_BF28usize));
                let method_call = platform::guest_fn!(platform::rel(0x806E_C0D0usize), fn(u32, u32, u32, f32, f32) -> u32);
                method_call(this as u32, 0, 0, global_5, global_6);
                let field_1ac = u32::from(read_u16(this + 0x1AC));
                write_u8(this + 0x1B1, 2);
                write_u16(this + 0x1AE, field_1ac as u16);
            } else {
                let field_17d = u32::from(read_u8(this + 0x17D));
                if field_17d != 0 {
                    let global_7 = read_f32(platform::rel(0x807C_BF2Cusize));
                    let global_8 = read_f32(platform::rel(0x807C_BF28usize));
                    let method_call = platform::guest_fn!(platform::rel(0x806E_C0D0usize), fn(u32, u32, u32, f32, f32) -> u32);
                    method_call(this as u32, 0, 0, global_7, global_8);
                    let field_1b2_3 = u32::from(read_u8(this + 0x1B2));
                    let field_1ac_2 = u32::from(read_u16(this + 0x1AC));
                    write_u8(this + 0x17A, 1);
                    write_u8(this + 0x1B1, 2);
                    write_u16(this + 0x1AE, field_1ac_2 as u16);
                    if field_1b2_3 == 0 {
                        call2(platform::rel(0x806E_C830usize), this as u32, 1);
                        write_u8(this + 0x1B2, 1);
                    } else {
                        if field_1b2_3 == 2 {
                            let method_call = platform::guest_fn!(0x8016_62E0, fn(u32, u32) -> f32);
                            let result_26 = method_call((this + 0x180) as u32, 0);
                            call2(platform::rel(0x806E_C830usize), this as u32, 1);
                            let method_call = platform::guest_fn!(0x8016_62F0, fn(u32, u32, f32) -> u32);
                            method_call((this + 0x180) as u32, 0, result_26);
                            write_u8(this + 0x1B2, 1);
                        }
                    }
                    let global_9 = read_u32(0x8042_9D5C);
                    call2(0x8006_A4B0, stack as u32, (this + 0x16C) as u32);
                    call4(0x8019_7F00, global_9, 0x231, stack as u32, 0);
                }
            }
        }
    }
    let result_31 = call1(platform::rel(0x806E_C930usize), this as u32);
    result_31
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806ECF60` (`d_basesNP`), 172 bytes.
pub unsafe fn step_through_80239e30_806ecf60(arg3: u32, arg4: u32) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807C_BEE8usize));
    let result = call3(0x8023_9E30, arg3.wrapping_add(4), global, platform::rel(0x807C_BEE0u32));
    write_u32(stack + 8, result);
    call6(0x8016_9D90, arg3.wrapping_add(8), (stack + 8) as u32, arg4, 0x20, 1, 0);
    call1(0x8006_4BF0, arg3.wrapping_add(8));
    let global_2 = read_u32(platform::rel(0x807C_BEF0usize));
    let result_4 = call2(0x8023_A0B0, arg3.wrapping_add(4), global_2);
    write_u32(stack, result_4);
    write_u32(stack + 4, result);
    let result_5 = call5(0x8016_50D0, arg3.wrapping_add(0x48), (stack + 4) as u32, stack as u32, arg4, 0);
    result_5
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806EDCB0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806edcb0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806EDCC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806edcc0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806EDD30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806edd30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806EDD40` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806edd40() {
}

/// Calls `0x806ED080`.
///
/// # Original (untabled)
/// - Address: `0x806EDD50` (`d_basesNP`), 8 bytes.
pub unsafe fn call_806ed080_806edd50(this: usize) -> u32 {
    let field_1392 = u32::from(read_u8(this + 0x1392));
    let result = call2(platform::rel(0x806E_D080usize), this as u32, field_1392);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806EDD60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806edd60() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806EDD70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806edd70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806EDE60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806ede60() {
}

/// Runs 16 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806EDFB0` (`d_basesNP`), 448 bytes.
pub unsafe fn step_through_802dca98_806edfb0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x1044), platform::rel(0x8069_48F0u32), 0x5C, 9);
        if arg3.wrapping_add(0xEA4) != 0 {
            if arg3.wrapping_add(0xEA4) != 0 {
                if arg3.wrapping_add(0xF24) != 0 {
                    if arg3.wrapping_add(0xF90) != 0 {
                        if arg3.wrapping_add(0xF90) != 0 {
                            if arg3.wrapping_add(0xFD0) != 0 {
                                if arg3.wrapping_add(0xFD0) != 0 {
                                    if arg3.wrapping_add(0xFE8) != 0 {
                                        call2(0x8015_F9F0, arg3.wrapping_add(0xFE8), 0);
                                    }
                                }
                            }
                            if arg3.wrapping_add(0xF94) != 0 {
                                if arg3.wrapping_add(0xF94) != 0 {
                                    if arg3.wrapping_add(0xFAC) != 0 {
                                        call2(0x8015_F9F0, arg3.wrapping_add(0xFAC), 0);
                                    }
                                }
                            }
                        }
                    }
                    call4(0x802D_CA98, arg3.wrapping_add(0xF24), platform::rel(0x8060_1D10u32), 8, 7);
                }
                if arg3.wrapping_add(0xEEC) != 0 {
                    call2(0x8016_8D80, arg3.wrapping_add(0xEEC), 0);
                }
                call2(0x8016_9D20, arg3.wrapping_add(0xEAC), 0xFFFF_FFFF);
            }
        }
        call4(0x802D_CA98, arg3.wrapping_add(0x5A4), platform::rel(0x806E_BF90u32), 0x180, 6);
        if arg3.wrapping_add(0x3F0) != 0 {
            call2(0x8016_5E70, arg3.wrapping_add(0x570), 0xFFFF_FFFF);
            if arg3.wrapping_add(0x3F0) != 0 {
                if arg3.wrapping_add(0x470) != 0 {
                    if arg3.wrapping_add(0x4DC) != 0 {
                        if arg3.wrapping_add(0x4DC) != 0 {
                            if arg3.wrapping_add(0x51C) != 0 {
                                if arg3.wrapping_add(0x51C) != 0 {
                                    if arg3.wrapping_add(0x534) != 0 {
                                        call2(0x8015_F9F0, arg3.wrapping_add(0x534), 0);
                                    }
                                }
                            }
                            if arg3.wrapping_add(0x4E0) != 0 {
                                if arg3.wrapping_add(0x4E0) != 0 {
                                    if arg3.wrapping_add(0x4F8) != 0 {
                                        call2(0x8015_F9F0, arg3.wrapping_add(0x4F8), 0);
                                    }
                                }
                            }
                        }
                    }
                    call4(0x802D_CA98, arg3.wrapping_add(0x470), platform::rel(0x8060_1D10u32), 8, 7);
                }
                if arg3.wrapping_add(0x438) != 0 {
                    call2(0x8016_8D80, arg3.wrapping_add(0x438), 0);
                }
                call2(0x8016_9D20, arg3.wrapping_add(0x3F8), 0xFFFF_FFFF);
            }
        }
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
/// - Address: `0x806EE510` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806ee510(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806EE5A0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806ee5a0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x806EE740` (`d_basesNP`), 48 bytes.
pub unsafe fn create_806ee740() -> u32 {
    let result = call1(0x8016_28C0, 0x3C0);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x806E_EBC0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Calls `0x806C1820`.
///
/// # Original (untabled)
/// - Address: `0x806EE770` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_806c1820_806ee770(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x806C_1820usize), arg3);
    result
}

/// Calls `0x806C1BC0`.
///
/// # Original (untabled)
/// - Address: `0x806EE780` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_806c1bc0_806ee780(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x806C_1BC0usize), arg3);
    result
}

/// Calls the virtual method in slot `+0x148`.
///
/// # Original (untabled)
/// - Address: `0x806EE960` (`d_basesNP`), 88 bytes.
pub unsafe fn call_slot_148_806ee960(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x148) as usize;
    call1(method, this as u32);
    let field_6ec = u32::from(read_u16(this + 0x6EC));
    write_u32(this + 0x480, 0x10);
    write_u16(this + 0x6E8, 0xF);
    write_u16(this + 0x6F4, field_6ec as u16);
    write_u32(this + 0x360, 1);
    field_6ec
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806EE9C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806ee9c0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806EF070` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800642b0_806ef070(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8006_42B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806EF0D0` (`d_basesNP`), 236 bytes.
pub unsafe fn step_through_8016d4b0_806ef0d0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if (this as u32) != 0 {
            if ((this + 0x5B0) as u32) != 0 {
                write_u32(this + 0x5B0, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x5B0) as u32, 0x8032_9958);
                if ((this + 0x5B0) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x5B0) as u32, 0);
                }
            }
            if ((this + 0x488) as u32) != 0 {
                write_u32(this + 0x488, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x488) as u32, 0x8032_9958);
                if ((this + 0x488) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x488) as u32, 0);
                }
            }
            call2(0x8016_76A0, (this + 0x434) as u32, 0xFFFF_FFFF);
            call2(0x8016_9D20, (this + 0x3F0) as u32, 0xFFFF_FFFF);
            call2(0x8006_9060, (this + 0x3D0) as u32, 0xFFFF_FFFF);
            call2(0x8006_71B0, this as u32, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806EF1C0` (`d_basesNP`), 292 bytes.
pub unsafe fn step_through_806ef3b0_806ef1c0() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_EA20usize));
    let global_2 = read_u32(platform::rel(0x807F_EA24usize));
    let global_3 = read_u32(platform::rel(0x807F_EA28usize));
    let global_4 = read_u32(platform::rel(0x807F_EA2Cusize));
    let global_5 = read_u32(platform::rel(0x807F_EA30usize));
    let global_6 = read_u32(platform::rel(0x807F_EA34usize));
    let global_7 = read_u32(platform::rel(0x807F_EA38usize));
    let global_8 = read_u32(platform::rel(0x807F_EA3Cusize));
    let global_9 = read_u32(platform::rel(0x807F_EA40usize));
    write_u32(stack, global);
    write_u32(stack + 4, global_2);
    write_u32(stack + 8, global_3);
    write_u32(stack + 0xC, global_4);
    write_u32(stack + 0x10, global_5);
    write_u32(stack + 0x14, global_6);
    write_u32(stack + 0x18, global_7);
    write_u32(stack + 0x1C, global_8);
    write_u32(stack + 0x20, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x806E_F3B0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x807F_EA38u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x8082_E7E4u32), platform::rel(0x807F_EA44u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_E7F0usize), local_20);
    write_u32(platform::rel(0x8082_E7F4usize), local_24);
    write_u32(platform::rel(0x8082_E7F8usize), local_28);
    write_u32(platform::rel(0x8082_E7FCusize), local_14);
    write_u32(platform::rel(0x8082_E800usize), local_18);
    write_u32(platform::rel(0x8082_E804usize), local_1c);
    write_u32(platform::rel(0x8082_E808usize), local_8);
    write_u32(platform::rel(0x8082_E80Cusize), local_c);
    write_u32(platform::rel(0x8082_E810usize), local_10);
    write_u32(platform::rel(0x8082_E7E4usize), platform::rel(0x807F_EA64u32));
    write_u32(platform::rel(0x8082_E814usize), result);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_3 = method_call(platform::rel(0x8082_E7E4u32), platform::rel(0x806E_F350u32), platform::rel(0x8082_E7D8u32), platform::rel(0x807F_EA64u32), local_c, local_8, local_1c, local_18);
    result_3
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806EF2F0` (`d_basesNP`), 88 bytes.
pub unsafe fn destroy_806ef2f0(arg3: u32, arg4: u32) {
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
/// - Address: `0x806EF3C0` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_806ef4a0_806ef3c0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x806E_F4A0usize), field_30);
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
/// - Address: `0x806EF610` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806ef610(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806EF730` (`d_basesNP`), 92 bytes.
pub unsafe fn call_slot_18_806ef730(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_BFD8usize));
    let global_2 = read_f32(platform::rel(0x807C_BFDCusize));
    let field_4 = read_u32(this + 4);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_u8(this + 0x348, (field_4 & 1) as u8);
    write_u16(this + 0x100, 0);
    write_u16(this + 0x102, 0);
    write_u16(this + 0x104, 0x2000);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, global_2);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, f32) -> u32);
    let result = method_call((this + 0x394) as u32, platform::rel(0x8082_E828u32), 0, field_4 & 1, global);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806EF790` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_800df180_806ef790(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_A038);
    let result = call4(0x800D_F180, global.wrapping_add(4), platform::rel(0x807F_EAF0u32), platform::rel(0x807F_EADCu32), global);
    write_u32(this + 0x400, result);
    let result_2 = call2(0x8023_9E30, (this + 0x400) as u32, platform::rel(0x807F_EB00u32));
    write_u32(stack, result_2);
    call6(0x8016_A3A0, (this + 0x404) as u32, stack as u32, (this + 0x3D0) as u32, 0x20, 1, 0);
    let result_4 = call1(0x8006_4BD0, (this + 0x404) as u32);
    result_4
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806EF820` (`d_basesNP`), 316 bytes.
pub unsafe fn step_through_80064f50_806ef820(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls `0x806EF880`.
///
/// # Original (untabled)
/// - Address: `0x806EF870` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_806ef880_806ef870(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x806E_F880usize), arg3);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806EF880` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_80064af0_806ef880(this: usize) -> u32 {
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
    call2(0x8016_A170, (this + 0x404) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x404) as u32, (this + 0xDC) as u32);
    let result_8 = call2(0x8016_A1A0, (this + 0x404) as u32, 0);
    result_8
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x806EF960` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_806ef960(this: usize) -> u32 {
    let object_404 = read_u32(this + 0x404) as usize;
    let method = read_u32(object_404 + 0x14) as usize;
    call1(method, (this + 0x404) as u32);
    1
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x806EF990` (`d_basesNP`), 24 bytes.
pub unsafe fn copy_into_e8_806ef990(this: usize) {
    let global = read_f32(platform::rel(0x807C_BFDCusize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806EF9B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806ef9b0() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806EF9C0` (`d_basesNP`), 24 bytes.
pub unsafe fn call_slot_18_806ef9c0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call2(method, (this + 0x394) as u32, platform::rel(0x8082_E868u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806EFA80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806efa80() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806EFAF0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806efaf0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806EFB00` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806efb00() {
}

/// Calls `0x80064F50`.
///
/// # Original (untabled)
/// - Address: `0x806EFB10` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_80064f50_806efb10(arg3: u32) -> u32 {
    let result = call2(0x8006_4F50, arg3, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806EFB20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806efb20() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806EFB30` (`d_basesNP`), 124 bytes.
pub unsafe fn step_through_8016a340_806efb30(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_A340, arg3.wrapping_add(0x404), 0xFFFF_FFFF);
        if arg3 != 0 {
            call2(0x8006_9060, arg3.wrapping_add(0x3D0), 0xFFFF_FFFF);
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
/// - Address: `0x806EFBB0` (`d_basesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_806efbb0() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_EC80usize));
    let global_2 = read_u32(platform::rel(0x807F_EC84usize));
    let global_3 = read_u32(platform::rel(0x807F_EC88usize));
    let global_4 = read_u32(platform::rel(0x807F_EC8Cusize));
    let global_5 = read_u32(platform::rel(0x807F_EC90usize));
    let global_6 = read_u32(platform::rel(0x807F_EC94usize));
    let global_7 = read_u32(platform::rel(0x807F_EC98usize));
    let global_8 = read_u32(platform::rel(0x807F_EC9Cusize));
    let global_9 = read_u32(platform::rel(0x807F_ECA0usize));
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
    method_call(platform::rel(0x8082_E828u32), platform::rel(0x807F_ECC8u32), platform::rel(0x807F_EC98u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_E828usize), platform::rel(0x807F_ED00u32));
    write_u32(platform::rel(0x8082_E834usize), local_44);
    write_u32(platform::rel(0x8082_E838usize), local_48);
    write_u32(platform::rel(0x8082_E83Cusize), local_4c);
    write_u32(platform::rel(0x8082_E840usize), local_38);
    write_u32(platform::rel(0x8082_E844usize), local_3c);
    write_u32(platform::rel(0x8082_E848usize), local_40);
    write_u32(platform::rel(0x8082_E84Cusize), local_2c);
    write_u32(platform::rel(0x8082_E850usize), local_30);
    write_u32(platform::rel(0x8082_E854usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_E828u32), platform::rel(0x806E_FD70u32), platform::rel(0x8082_E818u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x807F_ECA4usize));
    let global_11 = read_u32(platform::rel(0x807F_ECA8usize));
    let global_12 = read_u32(platform::rel(0x807F_ECACusize));
    let global_13 = read_u32(platform::rel(0x807F_ECB0usize));
    let global_14 = read_u32(platform::rel(0x807F_ECB4usize));
    let global_15 = read_u32(platform::rel(0x807F_ECB8usize));
    let global_16 = read_u32(platform::rel(0x807F_ECBCusize));
    let global_17 = read_u32(platform::rel(0x807F_ECC0usize));
    let global_18 = read_u32(platform::rel(0x807F_ECC4usize));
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
    method_call(platform::rel(0x8082_E868u32), platform::rel(0x807F_ECE4u32), platform::rel(0x807F_ECBCu32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_E868usize), platform::rel(0x807F_ED00u32));
    write_u32(platform::rel(0x8082_E874usize), local_20);
    write_u32(platform::rel(0x8082_E878usize), local_24);
    write_u32(platform::rel(0x8082_E87Cusize), local_28);
    write_u32(platform::rel(0x8082_E880usize), local_14);
    write_u32(platform::rel(0x8082_E884usize), local_18);
    write_u32(platform::rel(0x8082_E888usize), local_1c);
    write_u32(platform::rel(0x8082_E88Cusize), global_10);
    write_u32(platform::rel(0x8082_E890usize), local_c);
    write_u32(platform::rel(0x8082_E894usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8082_E868u32), platform::rel(0x806E_FD70u32), platform::rel(0x8082_E858u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806EFDD0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806efdd0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806EFE60` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806efe60(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806F00A0` (`d_basesNP`), 88 bytes.
pub unsafe fn destroy_806f00a0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_7EC0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806F0100` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_806f0100(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F0B10` (`d_basesNP`), 124 bytes.
pub unsafe fn step_through_80064540_806f0b10(this: usize) -> u32 {
    let result = call1(0x8006_4540, this as u32);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let object_394 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394 + 0x28) as usize;
        let result_2 = call1(method_2, (this + 0x394) as u32);
        let vtable = read_u32(result_2 as usize) as usize;
        let method = read_u32(vtable + 0x14) as usize;
        let result_3 = call2(method, result_2, platform::rel(0x8082_E970u32));
        chosen = (((0u32.wrapping_sub(result_3) | result_3) >> 31).leading_zeros()) >> 5;
    }
    chosen
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x806F0B90` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_806f0b90(this: usize) -> u32 {
    let object_3f0 = read_u32(this + 0x3F0) as usize;
    let method = read_u32(object_3f0 + 0x14) as usize;
    call1(method, (this + 0x3F0) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F1330` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f1330() {
}

/// Writes fixed values, starting at `+0x957`.
///
/// # Original (untabled)
/// - Address: `0x806F1450` (`d_basesNP`), 28 bytes.
pub unsafe fn reset_957_806f1450(this: usize) {
    write_u8(this + 0x957, 1);
    write_u16(this + 0x744, 0x40);
    write_u32(this + 0x72C, 0x50);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F1470` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f1470() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F1550` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f1550() {
}

/// Stores to `+0x738`.
///
/// # Original (untabled)
/// - Address: `0x806F15F0` (`d_basesNP`), 16 bytes.
pub unsafe fn set_738_806f15f0(this: usize) {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x738, field_4.rotate_left(24) & 0xFFF0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F1600` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f1600() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806F1610` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_18_806f1610(this: usize) -> u32 {
    let field_738 = read_u32(this + 0x738);
    write_u32(this + 0x738, field_738.wrapping_sub(1));
    if (field_738.wrapping_sub(1) as i32) > 0 {
        return this as u32;
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call2(method, (this + 0x394) as u32, platform::rel(0x8082_E8B0u32));
    result
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F16C0` (`d_basesNP`), 236 bytes.
pub unsafe fn step_through_802dca98_806f16c0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x700), platform::rel(0x8060_1D10u32), 8, 3);
        call4(0x802D_CA98, arg3.wrapping_add(0x610), platform::rel(0x8069_48F0u32), 0x5C, 2);
        if arg3.wrapping_add(0x4F4) != 0 {
            if arg3.wrapping_add(0x4F4) != 0 {
                call2(0x802D_7B20, arg3.wrapping_add(0x4F4), 0);
            }
        }
        call2(0x8016_76A0, arg3.wrapping_add(0x4C8), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x4A0) != 0 {
            call2(0x8016_7EC0, arg3.wrapping_add(0x4A0), 0);
        }
        call4(0x802D_CA98, arg3.wrapping_add(0x430), platform::rel(0x8064_B270u32), 0x38, 2);
        call2(0x8016_9D20, arg3.wrapping_add(0x3F0), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x3D0), 0xFFFF_FFFF);
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F17B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f17b0() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x806F17C0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_806f17c0() -> u32 {
    0
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F17D0` (`d_basesNP`), 852 bytes.
pub unsafe fn step_through_8015f7c0_806f17d0() -> u32 {
    // The original's frame of 0xb0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 42]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_C088usize));
    let global_2 = read_u32(platform::rel(0x807F_EF88usize));
    let global_3 = read_f32(platform::rel(0x807C_C0C8usize));
    let global_4 = read_u32(platform::rel(0x807F_EF8Cusize));
    let global_5 = read_u32(platform::rel(0x807F_EF90usize));
    let global_6 = read_u32(platform::rel(0x807F_EF94usize));
    let global_7 = read_u32(platform::rel(0x807F_EF98usize));
    let global_8 = read_u32(platform::rel(0x807F_EF9Cusize));
    let global_9 = read_u32(platform::rel(0x807F_EFA0usize));
    let global_10 = read_u32(platform::rel(0x807F_EFA4usize));
    let global_11 = read_u32(platform::rel(0x807F_EFA8usize));
    write_f32(platform::rel(0x8082_E898usize), global);
    write_f32(platform::rel(0x8082_E89Cusize), global_3);
    write_u32(stack + 0x6C, global_2);
    write_u32(stack + 0x70, global_4);
    write_u32(stack + 0x74, global_5);
    write_u32(stack + 0x78, global_6);
    write_u32(stack + 0x7C, global_7);
    write_u32(stack + 0x80, global_8);
    write_u32(stack + 0x84, global_9);
    write_u32(stack + 0x88, global_10);
    write_u32(stack + 0x8C, global_11);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32) -> u32);
    method_call(platform::rel(0x8082_E8B0u32), platform::rel(0x807F_F018u32), platform::rel(0x807F_EFA0u32), global_10, global_9, global_8, global_7, global_6, global);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_E8B0usize), platform::rel(0x807F_F088u32));
    write_u32(platform::rel(0x8082_E8BCusize), local_8c);
    write_u32(platform::rel(0x8082_E8C0usize), local_90);
    write_u32(platform::rel(0x8082_E8C4usize), local_94);
    write_u32(platform::rel(0x8082_E8C8usize), local_80);
    write_u32(platform::rel(0x8082_E8CCusize), local_84);
    write_u32(platform::rel(0x8082_E8D0usize), local_88);
    write_u32(platform::rel(0x8082_E8D4usize), local_74);
    write_u32(platform::rel(0x8082_E8D8usize), local_78);
    write_u32(platform::rel(0x8082_E8DCusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_E8B0u32), platform::rel(0x806F_1B30u32), platform::rel(0x8082_E8A0u32), local_78, local_74, local_88, local_84, local_80);
    let global_12 = read_u32(platform::rel(0x807F_EFACusize));
    let global_13 = read_u32(platform::rel(0x807F_EFB0usize));
    let global_14 = read_u32(platform::rel(0x807F_EFB4usize));
    let global_15 = read_u32(platform::rel(0x807F_EFB8usize));
    let global_16 = read_u32(platform::rel(0x807F_EFBCusize));
    let global_17 = read_u32(platform::rel(0x807F_EFC0usize));
    let global_18 = read_u32(platform::rel(0x807F_EFC4usize));
    let global_19 = read_u32(platform::rel(0x807F_EFC8usize));
    let global_20 = read_u32(platform::rel(0x807F_EFCCusize));
    write_u32(stack + 0x48, global_12);
    write_u32(stack + 0x4C, global_13);
    write_u32(stack + 0x50, global_14);
    write_u32(stack + 0x54, global_15);
    write_u32(stack + 0x58, global_16);
    write_u32(stack + 0x5C, global_17);
    write_u32(stack + 0x60, global_18);
    write_u32(stack + 0x64, global_19);
    write_u32(stack + 0x68, global_20);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_E8F0u32), platform::rel(0x807F_F034u32), platform::rel(0x807F_EFC4u32), global_19, global_18, global_17, global_16, global_15);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_E8F0usize), platform::rel(0x807F_F088u32));
    write_u32(platform::rel(0x8082_E8FCusize), local_68);
    write_u32(platform::rel(0x8082_E900usize), local_6c);
    write_u32(platform::rel(0x8082_E904usize), local_70);
    write_u32(platform::rel(0x8082_E908usize), local_5c);
    write_u32(platform::rel(0x8082_E90Cusize), local_60);
    write_u32(platform::rel(0x8082_E910usize), local_64);
    write_u32(platform::rel(0x8082_E914usize), local_50);
    write_u32(platform::rel(0x8082_E918usize), local_54);
    write_u32(platform::rel(0x8082_E91Cusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_E8F0u32), platform::rel(0x806F_1B30u32), platform::rel(0x8082_E8E0u32), local_54, local_50, local_64, local_60, local_5c);
    let global_21 = read_u32(platform::rel(0x807F_EFD0usize));
    let global_22 = read_u32(platform::rel(0x807F_EFD4usize));
    let global_23 = read_u32(platform::rel(0x807F_EFD8usize));
    let global_24 = read_u32(platform::rel(0x807F_EFDCusize));
    let global_25 = read_u32(platform::rel(0x807F_EFE0usize));
    let global_26 = read_u32(platform::rel(0x807F_EFE4usize));
    let global_27 = read_u32(platform::rel(0x807F_EFE8usize));
    let global_28 = read_u32(platform::rel(0x807F_EFECusize));
    let global_29 = read_u32(platform::rel(0x807F_EFF0usize));
    write_u32(stack + 0x24, global_21);
    write_u32(stack + 0x28, global_22);
    write_u32(stack + 0x2C, global_23);
    write_u32(stack + 0x30, global_24);
    write_u32(stack + 0x34, global_25);
    write_u32(stack + 0x38, global_26);
    write_u32(stack + 0x3C, global_27);
    write_u32(stack + 0x40, global_28);
    write_u32(stack + 0x44, global_29);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_E930u32), platform::rel(0x807F_F050u32), platform::rel(0x807F_EFE8u32), global_28, global_27, global_26, global_25, global_24);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_E930usize), platform::rel(0x807F_F088u32));
    write_u32(platform::rel(0x8082_E93Cusize), local_44);
    write_u32(platform::rel(0x8082_E940usize), local_48);
    write_u32(platform::rel(0x8082_E944usize), local_4c);
    write_u32(platform::rel(0x8082_E948usize), local_38);
    write_u32(platform::rel(0x8082_E94Cusize), local_3c);
    write_u32(platform::rel(0x8082_E950usize), local_40);
    write_u32(platform::rel(0x8082_E954usize), local_2c);
    write_u32(platform::rel(0x8082_E958usize), local_30);
    write_u32(platform::rel(0x8082_E95Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_E930u32), platform::rel(0x806F_1B30u32), platform::rel(0x8082_E920u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_30 = read_u32(platform::rel(0x807F_EFF4usize));
    let global_31 = read_u32(platform::rel(0x807F_EFF8usize));
    let global_32 = read_u32(platform::rel(0x807F_EFFCusize));
    let global_33 = read_u32(platform::rel(0x807F_F000usize));
    let global_34 = read_u32(platform::rel(0x807F_F004usize));
    let global_35 = read_u32(platform::rel(0x807F_F008usize));
    let global_36 = read_u32(platform::rel(0x807F_F00Cusize));
    let global_37 = read_u32(platform::rel(0x807F_F010usize));
    let global_38 = read_u32(platform::rel(0x807F_F014usize));
    write_u32(stack, global_30);
    write_u32(stack + 4, global_31);
    write_u32(stack + 8, global_32);
    write_u32(stack + 0xC, global_33);
    write_u32(stack + 0x10, global_34);
    write_u32(stack + 0x14, global_35);
    write_u32(stack + 0x18, global_36);
    write_u32(stack + 0x1C, global_37);
    write_u32(stack + 0x20, global_38);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_E970u32), platform::rel(0x807F_F070u32), platform::rel(0x807F_F00Cu32), global_37, global_36, global_35, global_34, global_33);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_E970usize), platform::rel(0x807F_F088u32));
    write_u32(platform::rel(0x8082_E97Cusize), local_20);
    write_u32(platform::rel(0x8082_E980usize), local_24);
    write_u32(platform::rel(0x8082_E984usize), local_28);
    write_u32(platform::rel(0x8082_E988usize), local_14);
    write_u32(platform::rel(0x8082_E98Cusize), local_18);
    write_u32(platform::rel(0x8082_E990usize), local_1c);
    write_u32(platform::rel(0x8082_E994usize), global_30);
    write_u32(platform::rel(0x8082_E998usize), local_c);
    write_u32(platform::rel(0x8082_E99Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_8 = method_call(platform::rel(0x8082_E970u32), platform::rel(0x806F_1B30u32), platform::rel(0x8082_E960u32), local_c, global_30, local_1c, local_18, local_14);
    result_8
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F1B90` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806f1b90(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806F1C20` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806f1c20(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F1D20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f1d20() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806F1E50` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806f1e50() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F1E60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f1e60() {
}

/// Calls `0x806F1EF0`.
///
/// # Original (untabled)
/// - Address: `0x806F1E70` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_806f1ef0_806f1e70(arg3: u32) -> u32 {
    call1(platform::rel(0x806F_1EF0usize), arg3);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F2310` (`d_basesNP`), 116 bytes.
pub unsafe fn step_through_802dca98_806f2310(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x39C), platform::rel(0x806F_1D30u32), 0x10, 0x10);
        call2(0x8006_42B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x806F2390` (`d_basesNP`), 116 bytes.
pub unsafe fn create_806f2390() -> u32 {
    let result = call1(0x8016_28C0, 0x7E0);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807F_F1B0u32));
        call5(0x802D_C9A0, result.wrapping_add(0x3DC), platform::rel(0x806F_2410u32), platform::rel(0x806F_2420u32), 0x10, 0x40);
        write_u32(result.wrapping_add(0x7DC) as usize, 0);
    }
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F2410` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f2410() {
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x806F24E0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_10_806f24e0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806F2510` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806f2510() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F2520` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f2520() {
}

/// Calls `0x806F2560`.
///
/// # Original (untabled)
/// - Address: `0x806F2530` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_806f2560_806f2530(arg3: u32) -> u32 {
    call1(platform::rel(0x806F_2560usize), arg3);
    1
}

/// Stores to `+0x3D0`.
///
/// # Original (untabled)
/// - Address: `0x806F2970` (`d_basesNP`), 16 bytes.
pub unsafe fn set_3d0_806f2970(this: usize) {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x3D0, field_4.rotate_left(12) & 0xFF0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F2980` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f2980() {
}

/// Stores to `+0x3D4`.
///
/// # Original (untabled)
/// - Address: `0x806F2A10` (`d_basesNP`), 16 bytes.
pub unsafe fn set_3d4_806f2a10(this: usize) {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x3D4, field_4.rotate_left(24) & 0xFFF0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F2A20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f2a20() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F2B10` (`d_basesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_806f2b10() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_F290usize));
    let global_2 = read_u32(platform::rel(0x807F_F294usize));
    let global_3 = read_u32(platform::rel(0x807F_F298usize));
    let global_4 = read_u32(platform::rel(0x807F_F29Cusize));
    let global_5 = read_u32(platform::rel(0x807F_F2A0usize));
    let global_6 = read_u32(platform::rel(0x807F_F2A4usize));
    let global_7 = read_u32(platform::rel(0x807F_F2A8usize));
    let global_8 = read_u32(platform::rel(0x807F_F2ACusize));
    let global_9 = read_u32(platform::rel(0x807F_F2B0usize));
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
    method_call(platform::rel(0x8082_E9B0u32), platform::rel(0x807F_F2D8u32), platform::rel(0x807F_F2A8u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_E9B0usize), platform::rel(0x807F_F314u32));
    write_u32(platform::rel(0x8082_E9BCusize), local_44);
    write_u32(platform::rel(0x8082_E9C0usize), local_48);
    write_u32(platform::rel(0x8082_E9C4usize), local_4c);
    write_u32(platform::rel(0x8082_E9C8usize), local_38);
    write_u32(platform::rel(0x8082_E9CCusize), local_3c);
    write_u32(platform::rel(0x8082_E9D0usize), local_40);
    write_u32(platform::rel(0x8082_E9D4usize), local_2c);
    write_u32(platform::rel(0x8082_E9D8usize), local_30);
    write_u32(platform::rel(0x8082_E9DCusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_E9B0u32), platform::rel(0x806F_2CD0u32), platform::rel(0x8082_E9A0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x807F_F2B4usize));
    let global_11 = read_u32(platform::rel(0x807F_F2B8usize));
    let global_12 = read_u32(platform::rel(0x807F_F2BCusize));
    let global_13 = read_u32(platform::rel(0x807F_F2C0usize));
    let global_14 = read_u32(platform::rel(0x807F_F2C4usize));
    let global_15 = read_u32(platform::rel(0x807F_F2C8usize));
    let global_16 = read_u32(platform::rel(0x807F_F2CCusize));
    let global_17 = read_u32(platform::rel(0x807F_F2D0usize));
    let global_18 = read_u32(platform::rel(0x807F_F2D4usize));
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
    method_call(platform::rel(0x8082_E9F0u32), platform::rel(0x807F_F2F8u32), platform::rel(0x807F_F2CCu32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_E9F0usize), platform::rel(0x807F_F314u32));
    write_u32(platform::rel(0x8082_E9FCusize), local_20);
    write_u32(platform::rel(0x8082_EA00usize), local_24);
    write_u32(platform::rel(0x8082_EA04usize), local_28);
    write_u32(platform::rel(0x8082_EA08usize), local_14);
    write_u32(platform::rel(0x8082_EA0Cusize), local_18);
    write_u32(platform::rel(0x8082_EA10usize), local_1c);
    write_u32(platform::rel(0x8082_EA14usize), global_10);
    write_u32(platform::rel(0x8082_EA18usize), local_c);
    write_u32(platform::rel(0x8082_EA1Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8082_E9F0u32), platform::rel(0x806F_2CD0u32), platform::rel(0x8082_E9E0u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F2D30` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806f2d30(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806F2DC0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806f2dc0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806F4440` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806f4440() -> u32 {
    1
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F4450` (`d_basesNP`), 228 bytes.
pub unsafe fn step_through_802dca98_806f4450(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x92F4), 0x8016_5E70, 0x2C, 0xF0);
        call4(0x802D_CA98, arg3.wrapping_add(0x69B4), 0x8016_76A0, 0x2C, 0xF0);
        call4(0x802D_CA98, arg3.wrapping_add(0x4074), 0x8016_6A70, 0x2C, 0xF0);
        call4(0x802D_CA98, arg3.wrapping_add(0xBF4), platform::rel(0x8064_B270u32), 0x38, 0xF0);
        call4(0x802D_CA98, arg3.wrapping_add(0x1F4), 0x8016_9D20, 0x40, 0x28);
        call2(0x8006_9060, arg3.wrapping_add(0x138), 0xFFFF_FFFF);
        call2(0x800C_D770, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x806F4540` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_806f4540() -> u32 {
    0
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x806F4550` (`d_basesNP`), 136 bytes.
pub unsafe fn create_806f4550() -> u32 {
    let result = call1(0x8016_28C0, 0x420);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_17D0);
        call2(0x8006_9020, result.wrapping_add(0x3D0), 0x8030_17D0);
        write_u32(result.wrapping_add(0x3EC) as usize, 0);
        write_u32(result.wrapping_add(0x3F4) as usize, 0);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_12C0u32));
        write_u32(result.wrapping_add(0x400) as usize, 0);
        call2(0x8016_A2F0, result.wrapping_add(0x404), platform::rel(0x8080_12C0u32));
        write_u32(result.wrapping_add(0x410) as usize, 0);
        write_u32(result.wrapping_add(0x414) as usize, 0);
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F45E0` (`d_basesNP`), 140 bytes.
pub unsafe fn step_through_8008c3e0_806f45e0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_C13Cusize));
    let global_2 = read_f32(platform::rel(0x807C_C140usize));
    let field_4 = read_u32(this + 4);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_u8(this + 0x348, (field_4 & 1) as u8);
    write_u8(this + 0x36D, 1);
    write_f32(this + 0x318, global_2);
    write_f32(this + 0x31C, global_2);
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, u32, f32) -> u32);
    method_call((this + 0x148) as u32, this as u32, platform::rel(0x807C_C118u32), field_4 & 1, global);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result_2 = call2(method, (this + 0x394) as u32, platform::rel(0x8082_EA30u32));
    result_2
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x806F4670` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_806f4670(this: usize) -> u32 {
    let object_404 = read_u32(this + 0x404) as usize;
    let method = read_u32(object_404 + 0x14) as usize;
    call1(method, (this + 0x404) as u32);
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F4950` (`d_basesNP`), 256 bytes.
pub unsafe fn step_through_80168180_806f4950(this: usize, arg4: u32) -> u32 {
    // The original's frame of 0xf0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 58]);
    let stack = locals.as_mut_ptr() as usize;
    call3(0x8016_8180, (this + 0x404) as u32, 0, (stack + 0x88) as u32);
    let global = read_f32(platform::rel(0x807C_C160usize));
    let global_2 = read_f32(platform::rel(0x807C_C16Cusize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x28) as u32, global, global_2, global);
    call3(0x801C_0540, (stack + 0x88) as u32, (stack + 0x28) as u32, (stack + 0x88) as u32);
    call2(0x8016_F130, (stack + 0x88) as u32, (stack + 0x18) as u32);
    let local_20 = read_f32(stack + 0x18);
    let field_ac = read_f32(this + 0xAC);
    let local_24 = read_f32(stack + 0x1C);
    let field_b0 = read_f32(this + 0xB0);
    let method_call = platform::guest_fn!(0x8015_2480, fn(u32, u32, f32, f32, f32) -> u32);
    let result_5 = method_call(arg4, (stack + 0x58) as u32, local_24, field_ac, local_20);
    let local_6c = read_f32(stack + 0x64);
    let local_7c = read_f32(stack + 0x74);
    let local_8c = read_f32(stack + 0x84);
    write_f32(stack + 0xC, local_6c);
    write_f32(this + 0xAC, fsubs(f64::from(local_6c), f64::from(fsubs(f64::from(local_20), f64::from(field_ac)))));
    let local_7c_2 = read_f32(stack + 0x74);
    let local_6c_2 = read_f32(stack + 0x64);
    let local_8c_2 = read_f32(stack + 0x84);
    write_f32(stack + 0x10, local_7c);
    write_f32(this + 0xB0, fsubs(f64::from(local_7c_2), f64::from(fsubs(f64::from(local_24), f64::from(field_b0)))));
    write_f32(stack + 0x14, local_8c);
    write_f32(stack, local_6c_2);
    write_f32(stack + 4, local_7c_2);
    write_f32(stack + 8, local_8c_2);
    result_5
}

/// Stores 12 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x806F4A50` (`d_basesNP`), 140 bytes.
pub unsafe fn copy_into_e8_806f4a50(this: usize, arg4: usize) -> f32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_e8 = read_f32(arg4 + 0xE8);
    let global = read_f32(platform::rel(0x807C_C18Cusize));
    let global_2 = read_f32(platform::rel(0x807C_C170usize));
    let field_7f833e88 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x807C_C178u32))) as usize);
    let global_3 = read_f32(platform::rel(0x807C_C190usize));
    let global_4 = read_f32(platform::rel(0x807C_C160usize));
    let global_5 = read_f32(platform::rel(0x807C_C194usize));
    let field_7f833e80 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x807C_C180u32))) as usize);
    let global_6 = read_f32(platform::rel(0x807C_C198usize));
    let field_7f833e78 = read_u16(((field_348 << 1).wrapping_add(platform::rel(0x807C_C188u32))) as usize) as i16 as u32;
    write_f32(this + 0xE8, fadds(f64::from((f64::from(global) * f64::from(field_e8)) as f32), f64::from(field_7f833e88)));
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_4);
    write_u32(this + 0x418, 0);
    write_f32(this + 0x114, global_5);
    write_f32(this + 0xF4, field_7f833e80);
    write_f32(this + 0x118, global_2);
    write_f32(this + 0xF8, global_2);
    write_f32(this + 0x11C, global_6);
    write_u16(this + 0x100, 0xE000);
    write_u16(this + 0x102, field_7f833e78 as u16);
    write_u16(this + 0x104, 0);
    global_2
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x806F4AE0` (`d_basesNP`), 24 bytes.
pub unsafe fn copy_into_e8_806f4ae0(this: usize) {
    let global = read_f32(platform::rel(0x807C_C160usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F4B00` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f4b00() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F4C70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f4c70() {
}

/// Stores 6 fields, starting at `+0x100`.
///
/// # Original (untabled)
/// - Address: `0x806F4D40` (`d_basesNP`), 152 bytes.
pub unsafe fn copy_into_100_806f4d40(this: usize) -> f32 {
    let field_e8 = read_f32(this + 0xE8);
    let global = read_f32(platform::rel(0x807C_C160usize));
    if field_e8 >= global {
        let field_3f8 = u32::from(read_u16(this + 0x3F8));
        let field_3fc = u32::from(read_u16(this + 0x3FC));
        let field_3fa = u32::from(read_u16(this + 0x3FA));
        let field_100 = read_u16(this + 0x100) as i16 as u32;
        let field_102 = read_u16(this + 0x102) as i16 as u32;
        let field_104 = read_u16(this + 0x104) as i16 as u32;
        write_u16(this + 0x100, (field_100.wrapping_add(field_3f8 as i16 as u32)) as u16);
        write_u16(this + 0x102, (field_102.wrapping_add(field_3fa as i16 as u32)) as u16);
        write_u16(this + 0x104, (field_104.wrapping_add(field_3fc as i16 as u32)) as u16);
        return field_e8;
    }
    let field_3f8_2 = u32::from(read_u16(this + 0x3F8));
    let field_3fa_2 = u32::from(read_u16(this + 0x3FA));
    let field_100_2 = read_u16(this + 0x100) as i16 as u32;
    let field_3fc_2 = u32::from(read_u16(this + 0x3FC));
    let field_102_2 = read_u16(this + 0x102) as i16 as u32;
    let field_104_2 = read_u16(this + 0x104) as i16 as u32;
    write_u16(this + 0x100, (field_100_2.wrapping_sub(field_3f8_2 as i16 as u32)) as u16);
    write_u16(this + 0x102, (field_102_2.wrapping_sub(field_3fa_2 as i16 as u32)) as u16);
    write_u16(this + 0x104, (field_104_2.wrapping_sub(field_3fc_2 as i16 as u32)) as u16);
    field_e8
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F4DE0` (`d_basesNP`), 96 bytes.
pub unsafe fn step_through_8006a4b0_806f4de0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_0 = read_u32(this);
    let global = read_u32(0x8042_9D5C);
    call3(0x8006_A4B0, stack as u32, (this + 0xAC) as u32, this as u32);
    let result_2 = call5(0x8019_8660, global, 0x1ED, field_0, stack as u32, 0);
    result_2
}

/// Stores to `+0x100`.
///
/// # Original (untabled)
/// - Address: `0x806F4E40` (`d_basesNP`), 20 bytes.
pub unsafe fn set_100_806f4e40(this: usize) {
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    write_u16(this + 0x100, field_100.wrapping_add(0x1400) as u16);
}

/// Calls `0x806F4730`.
///
/// # Original (untabled)
/// - Address: `0x806F4E50` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_806f4730_806f4e50(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x806F_4730usize), arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F4E60` (`d_basesNP`), 124 bytes.
pub unsafe fn step_through_8016a340_806f4e60(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_A340, arg3.wrapping_add(0x404), 0xFFFF_FFFF);
        if arg3 != 0 {
            call2(0x8006_9060, arg3.wrapping_add(0x3D0), 0xFFFF_FFFF);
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
/// - Address: `0x806F4EE0` (`d_basesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_806f4ee0() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8080_1438usize));
    let global_2 = read_u32(platform::rel(0x8080_143Cusize));
    let global_3 = read_u32(platform::rel(0x8080_1440usize));
    let global_4 = read_u32(platform::rel(0x8080_1444usize));
    let global_5 = read_u32(platform::rel(0x8080_1448usize));
    let global_6 = read_u32(platform::rel(0x8080_144Cusize));
    let global_7 = read_u32(platform::rel(0x8080_1450usize));
    let global_8 = read_u32(platform::rel(0x8080_1454usize));
    let global_9 = read_u32(platform::rel(0x8080_1458usize));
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
    method_call(platform::rel(0x8082_EA30u32), platform::rel(0x8080_1480u32), platform::rel(0x8080_1450u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_EA30usize), platform::rel(0x8080_14C0u32));
    write_u32(platform::rel(0x8082_EA3Cusize), local_44);
    write_u32(platform::rel(0x8082_EA40usize), local_48);
    write_u32(platform::rel(0x8082_EA44usize), local_4c);
    write_u32(platform::rel(0x8082_EA48usize), local_38);
    write_u32(platform::rel(0x8082_EA4Cusize), local_3c);
    write_u32(platform::rel(0x8082_EA50usize), local_40);
    write_u32(platform::rel(0x8082_EA54usize), local_2c);
    write_u32(platform::rel(0x8082_EA58usize), local_30);
    write_u32(platform::rel(0x8082_EA5Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_EA30u32), platform::rel(0x806F_50A0u32), platform::rel(0x8082_EA20u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x8080_145Cusize));
    let global_11 = read_u32(platform::rel(0x8080_1460usize));
    let global_12 = read_u32(platform::rel(0x8080_1464usize));
    let global_13 = read_u32(platform::rel(0x8080_1468usize));
    let global_14 = read_u32(platform::rel(0x8080_146Cusize));
    let global_15 = read_u32(platform::rel(0x8080_1470usize));
    let global_16 = read_u32(platform::rel(0x8080_1474usize));
    let global_17 = read_u32(platform::rel(0x8080_1478usize));
    let global_18 = read_u32(platform::rel(0x8080_147Cusize));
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
    method_call(platform::rel(0x8082_EA70u32), platform::rel(0x8080_14A0u32), platform::rel(0x8080_1474u32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_EA70usize), platform::rel(0x8080_14C0u32));
    write_u32(platform::rel(0x8082_EA7Cusize), local_20);
    write_u32(platform::rel(0x8082_EA80usize), local_24);
    write_u32(platform::rel(0x8082_EA84usize), local_28);
    write_u32(platform::rel(0x8082_EA88usize), local_14);
    write_u32(platform::rel(0x8082_EA8Cusize), local_18);
    write_u32(platform::rel(0x8082_EA90usize), local_1c);
    write_u32(platform::rel(0x8082_EA94usize), global_10);
    write_u32(platform::rel(0x8082_EA98usize), local_c);
    write_u32(platform::rel(0x8082_EA9Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8082_EA70u32), platform::rel(0x806F_50A0u32), platform::rel(0x8082_EA60u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F5100` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806f5100(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806F5190` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806f5190(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F53C0` (`d_basesNP`), 24 bytes.
pub unsafe fn step_through_8007f900_806f53c0(arg3: u32, arg4: u32) -> u32 {
    if arg4 != 0 {
        let result = call1(0x8007_F900, arg3.wrapping_add(0x584));
        return result;
    }
    let result_2 = call1(0x8007_F950, arg3.wrapping_add(0x584));
    result_2
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F53E0` (`d_basesNP`), 140 bytes.
pub unsafe fn step_through_8016a0f0_806f53e0(arg3: u32, arg4: u32) -> u32 {
    if arg4 != 0 {
        call3(0x8016_A0F0, arg3.wrapping_add(0x544), 1, 0);
    } else {
        call3(0x8016_A0F0, arg3.wrapping_add(0x544), 1, 1);
    }
    let chosen: u32;
    if arg4 != 0 {
        call1(0x8007_F900, arg3.wrapping_add(0x668));
        let result_4 = call1(0x8007_F900, arg3.wrapping_add(0x584));
        chosen = result_4;
    } else {
        call1(0x8007_F950, arg3.wrapping_add(0x668));
        let result_6 = call1(0x8007_F950, arg3.wrapping_add(0x584));
        chosen = result_6;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F55C0` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_virtual_806f55c0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x298) as usize;
    call1(method_2, this as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_4 = read_u32(object_60_2 + 0x29C) as usize;
    call1(method_4, this as u32);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_3 + 0xD4) as usize;
    call2(method_3, this as u32, platform::rel(0x8082_EAACu32));
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x1C) as usize;
    call1(method, (this + 0x394) as u32);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F5980` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_801c0bd0_806f5980(this: usize) -> u32 {
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_ac, field_b0, field_b4);
    call2(0x8016_A170, (this + 0x544) as u32, (this + 0x7C) as u32);
    let result_3 = call2(0x8016_A150, (this + 0x544) as u32, (this + 0xDC) as u32);
    result_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F5A60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f5a60() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F5A70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f5a70() {
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x806F5A80` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_806f5a80(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    let result = call1(method, (this + 0x544) as u32);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F5A90` (`d_basesNP`), 292 bytes.
pub unsafe fn step_through_800690c0_806f5a90(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8037_7C48);
    call5(0x8006_90C0, (this + 0x524) as u32, 0xFFFF_FFFF, global, 0, 0x20);
    let global_2 = read_u32(0x8042_A038);
    let result_2 = call3(0x800D_F180, global_2.wrapping_add(4), platform::rel(0x8080_1584u32), platform::rel(0x8080_1568u32));
    write_u32(this + 0x540, result_2);
    let result_3 = call2(0x8023_9E30, (this + 0x540) as u32, platform::rel(0x8080_1584u32));
    write_u32(stack + 4, result_3);
    call6(0x8016_9D90, (this + 0x544) as u32, (stack + 4) as u32, (this + 0x524) as u32, 0x60, 1, 0);
    let object_548 = read_u32(this + 0x548) as usize;
    let chosen: u32;
    if (object_548 as u32) != 0 {
        write_u32(stack, 0x802F_8FF0);
        let vtable = read_u32(object_548) as usize;
        let method_2 = read_u32(vtable + 8) as usize;
        let result_5 = call2(method_2, object_548 as u32, stack as u32);
        let chosen_2: u32;
        if result_5 != 0 {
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
        chosen_3 = object_548 as u32;
    } else {
        chosen_3 = 0;
    }
    let vtable_2 = read_u32(chosen_3 as usize) as usize;
    let method = read_u32(vtable_2 + 0x20) as usize;
    call3(method, chosen_3, 0x0003_0001, 0);
    call1(0x8006_4BE0, (this + 0x544) as u32);
    let result_8 = call1(0x8006_90E0, (this + 0x524) as u32);
    result_8
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F5BC0` (`d_basesNP`), 296 bytes.
pub unsafe fn step_through_8007fb10_806f5bc0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_C1C4usize));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x74C, field_ac);
    let global_2 = read_f32(platform::rel(0x807C_C1C8usize));
    write_f32(this + 0x758, field_ac);
    let global_3 = read_f32(platform::rel(0x807C_C1CCusize));
    write_f32(this + 0x750, field_b0);
    let global_4 = read_f32(platform::rel(0x807C_C1D0usize));
    write_f32(this + 0x754, field_b4);
    let global_5 = read_f32(platform::rel(0x807C_C1D4usize));
    write_f32(this + 0x75C, field_b0);
    write_f32(this + 0x760, field_b4);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(stack, global);
    write_f32(stack + 4, global);
    write_f32(stack + 8, global);
    write_f32(stack + 0xC, global_2);
    write_f32(stack + 0x10, global_3);
    write_f32(stack + 0x14, global_4);
    write_f32(stack + 0x18, global_5);
    write_u32(stack + 0x1C, 0);
    write_u32(stack + 0x20, 0);
    write_u32(stack + 0x24, 0);
    let field_38f = u32::from(read_u8(this + 0x38F));
    let method_call = platform::guest_fn!(0x8007_FB10, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x584) as u32, this as u32, (stack + 0xC) as u32, 3, field_38f, stack as u32, global_4, global_3, global_2, global, field_b4, field_b0);
    call1(0x8007_F900, (this + 0x584) as u32);
    let global_6 = read_f32(platform::rel(0x807C_C1D8usize));
    let global_7 = read_f32(platform::rel(0x807C_C1CCusize));
    let global_8 = read_f32(platform::rel(0x807C_C1DCusize));
    let global_9 = read_f32(platform::rel(0x807C_C1D4usize));
    write_f32(stack + 0xC, global_6);
    write_f32(stack + 0x10, global_7);
    write_f32(stack + 0x14, global_8);
    write_f32(stack + 0x18, global_9);
    write_u32(stack + 0x1C, 0);
    write_u32(stack + 0x20, 0);
    write_u32(stack + 0x24, 0);
    let field_38f_2 = u32::from(read_u8(this + 0x38F));
    let method_call = platform::guest_fn!(0x8007_FB10, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x668) as u32, this as u32, (stack + 0xC) as u32, 3, field_38f_2, stack as u32, global_8, global_7, global_6);
    call1(0x8007_F900, (this + 0x668) as u32);
    1
}

/// Calls the virtual method in slot `+0x2A0`.
///
/// # Original (untabled)
/// - Address: `0x806F5CF0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2a0_806f5cf0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2A0) as usize;
    let result = call1(method, this as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F5D00` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f5d00() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F5D10` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_806f5330_806f5d10(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(platform::rel(0x806F_5330usize), arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F5D70` (`d_basesNP`), 292 bytes.
pub unsafe fn step_through_806f52a0_806f5d70() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8080_1AE0usize));
    let global_2 = read_u32(platform::rel(0x8080_1AE4usize));
    let global_3 = read_u32(platform::rel(0x8080_1AE8usize));
    let global_4 = read_u32(platform::rel(0x8080_1AECusize));
    let global_5 = read_u32(platform::rel(0x8080_1AF0usize));
    let global_6 = read_u32(platform::rel(0x8080_1AF4usize));
    let global_7 = read_u32(platform::rel(0x8080_1AF8usize));
    let global_8 = read_u32(platform::rel(0x8080_1AFCusize));
    let global_9 = read_u32(platform::rel(0x8080_1B00usize));
    write_u32(stack, global);
    write_u32(stack + 4, global_2);
    write_u32(stack + 8, global_3);
    write_u32(stack + 0xC, global_4);
    write_u32(stack + 0x10, global_5);
    write_u32(stack + 0x14, global_6);
    write_u32(stack + 0x18, global_7);
    write_u32(stack + 0x1C, global_8);
    write_u32(stack + 0x20, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x806F_52A0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x8080_1AF8u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x8082_EAACu32), platform::rel(0x8080_1B04u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_EAB8usize), local_20);
    write_u32(platform::rel(0x8082_EABCusize), local_24);
    write_u32(platform::rel(0x8082_EAC0usize), local_28);
    write_u32(platform::rel(0x8082_EAC4usize), local_14);
    write_u32(platform::rel(0x8082_EAC8usize), local_18);
    write_u32(platform::rel(0x8082_EACCusize), local_1c);
    write_u32(platform::rel(0x8082_EAD0usize), local_8);
    write_u32(platform::rel(0x8082_EAD4usize), local_c);
    write_u32(platform::rel(0x8082_EAD8usize), local_10);
    write_u32(platform::rel(0x8082_EAACusize), platform::rel(0x8080_1B34u32));
    write_u32(platform::rel(0x8082_EADCusize), result);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_3 = method_call(platform::rel(0x8082_EAACu32), platform::rel(0x806F_5F00u32), platform::rel(0x8082_EAA0u32), platform::rel(0x8080_1B34u32), local_c, local_8, local_1c, local_18);
    result_3
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806F5EA0` (`d_basesNP`), 88 bytes.
pub unsafe fn destroy_806f5ea0(arg3: u32, arg4: u32) {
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
/// - Address: `0x806F5F60` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_806f6040_806f5f60(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x806F_6040usize), field_30);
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
/// - Address: `0x806F61B0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806f61b0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F6320` (`d_basesNP`), 400 bytes.
pub unsafe fn step_through_806f64b0_806f6320(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x524, (field_4 >> 12) & 3);
    call1(platform::rel(0x806F_64B0usize), this as u32);
    let global = read_f32(platform::rel(0x807C_C218usize));
    let field_524 = read_u32(this + 0x524);
    let global_2 = read_f32(platform::rel(0x807C_C21Cusize));
    let global_3 = read_f32(0x8042_BB08);
    let global_4 = read_f32(0x8042_BB0C);
    let field_7f833df8 = read_f32(((field_524 << 2).wrapping_add(platform::rel(0x807C_C208u32))) as usize);
    write_u32(this + 0x720, field_524.wrapping_add(1));
    write_f32(this + 0xDC, field_7f833df8);
    write_f32(this + 0xE0, field_7f833df8);
    write_f32(this + 0xE4, field_7f833df8);
    write_f32(this + 0xD0, global);
    write_f32(this + 0xD4, global);
    write_f32(this + 0xD8, global);
    write_f32(this + 0x320, global);
    write_f32(this + 0x324, global);
    write_f32(stack, global_4);
    write_f32(stack + 4, global_4);
    write_f32(stack + 8, fadds(f64::from(global_2), f64::from(global_3)));
    write_f32(stack + 0xC, fadds(f64::from(global_2), f64::from(global_3)));
    write_f32(this + 0x338, global_4);
    write_f32(this + 0x33C, global_4);
    write_f32(this + 0x340, fadds(f64::from(global_2), f64::from(global_3)));
    write_f32(this + 0x344, fadds(f64::from(global_2), f64::from(global_3)));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x148) as u32, this as u32, platform::rel(0x807C_C1E0u32), field_7f833df8, global_4, global);
    write_u8(this + 0x1E6, 1);
    call1(0x8008_C330, (this + 0x148) as u32);
    let global_5 = read_f32(platform::rel(0x807C_C220usize));
    let global_6 = read_f32(platform::rel(0x807C_C218usize));
    let global_7 = read_f32(platform::rel(0x807C_C224usize));
    let field_dc = read_f32(this + 0xDC);
    let field_e0 = read_f32(this + 0xE0);
    let global_8 = read_f32(0x8042_BB08);
    let global_9 = read_f32(0x8042_BB0C);
    write_f32(this + 0x16C, (f64::from(global_5) * f64::from(field_dc)) as f32);
    write_f32(this + 0x170, (f64::from(global_5) * f64::from(field_e0)) as f32);
    write_f32(this + 0x320, global_6);
    write_f32(this + 0x324, global_6);
    write_f32(this + 0x318, global_7);
    write_f32(this + 0x31C, global_7);
    write_f32(this + 0x328, global_8);
    write_f32(this + 0x32C, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x806F_6700usize), fn(u32, f32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, global_8, global_7, global_6, (f64::from(global_5) * f64::from(field_dc)) as f32, (f64::from(global_5) * f64::from(field_e0)) as f32);
    call1(platform::rel(0x806F_6A50usize), this as u32);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x844, field_ac);
    write_f32(this + 0x848, field_b0);
    write_f32(this + 0x84C, field_b4);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32) -> u32);
    method_call(this as u32, platform::rel(0x8082_EAF0u32), field_b0, field_ac);
    call1(0x8006_90E0, (this + 0x560) as u32);
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x806F66A0` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_10_806f66a0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let field_524 = read_u32(this + 0x524);
    let field_7f833df8 = read_f32(((field_524 << 2).wrapping_add(platform::rel(0x807C_C208u32))) as usize);
    write_f32(this + 0xDC, field_7f833df8);
    write_f32(this + 0xE0, field_7f833df8);
    write_f32(this + 0xE4, field_7f833df8);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F67E0` (`d_basesNP`), 52 bytes.
pub unsafe fn step_through_806f6700_806f67e0(arg3: u32) -> u32 {
    call1(platform::rel(0x806F_6700usize), arg3);
    let result_2 = call1(platform::rel(0x806F_6A50usize), arg3);
    result_2
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x806F6820` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_806f6820(this: usize) -> u32 {
    let object_580 = read_u32(this + 0x580) as usize;
    let method = read_u32(object_580 + 0x14) as usize;
    call1(method, (this + 0x580) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F6850` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f6850() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F6860` (`d_basesNP`), 120 bytes.
pub unsafe fn step_through_8016a5d0_806f6860(this: usize) -> u32 {
    let result = call1(0x8016_A5D0, this as u32);
    let field_574 = read_u32(this + 0x574);
    if field_574 != result {
        let object_530 = read_u32(this + 0x530) as usize;
        let method_2 = read_u32(object_530 + 0x10) as usize;
        call1(method_2, (this + 0x530) as u32);
        let object_5c0 = read_u32(this + 0x5C0) as usize;
        let method = read_u32(object_5c0 + 0x10) as usize;
        call1(method, (this + 0x5C0) as u32);
        let object_580 = read_u32(this + 0x580) as usize;
        let method_3 = read_u32(object_580 + 0x10) as usize;
        call1(method_3, (this + 0x580) as u32);
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F68E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f68e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F6970` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f6970() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F6980` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f6980() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F6A10` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f6a10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F6A20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f6a20() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F6A30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f6a30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F6A40` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f6a40() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F6AC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f6ac0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F6AD0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f6ad0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F6AE0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f6ae0() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x806F6E40` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_806f6e40() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x806F6E50` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_806f6e50() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x806F6E60` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_806f6e60() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x806F6E70` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_806f6e70() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x806F6E80` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_806f6e80() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x806F6E90` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_806f6e90() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x806F6EA0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_806f6ea0() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x806F6EB0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_806f6eb0() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x806F6EC0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_806f6ec0() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x806F6ED0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_806f6ed0() -> u32 {
    0
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F6EE0` (`d_basesNP`), 276 bytes.
pub unsafe fn step_through_802d7b20_806f6ee0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x724) != 0 {
            call2(0x802D_7B20, arg3.wrapping_add(0x724), 0);
        }
        if arg3.wrapping_add(0x5F8) != 0 {
            if arg3.wrapping_add(0x664) != 0 {
                if arg3.wrapping_add(0x664) != 0 {
                    if arg3.wrapping_add(0x6A4) != 0 {
                        if arg3.wrapping_add(0x6A4) != 0 {
                            if arg3.wrapping_add(0x6BC) != 0 {
                                call2(0x8015_F9F0, arg3.wrapping_add(0x6BC), 0);
                            }
                        }
                    }
                    if arg3.wrapping_add(0x668) != 0 {
                        if arg3.wrapping_add(0x668) != 0 {
                            if arg3.wrapping_add(0x680) != 0 {
                                call2(0x8015_F9F0, arg3.wrapping_add(0x680), 0);
                            }
                        }
                    }
                }
            }
            call4(0x802D_CA98, arg3.wrapping_add(0x5F8), platform::rel(0x8060_1D10u32), 8, 7);
        }
        if arg3.wrapping_add(0x5C0) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x5C0), 0);
        }
        call2(0x8016_9D20, arg3.wrapping_add(0x580), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x560), 0xFFFF_FFFF);
        call2(0x8016_6A70, arg3.wrapping_add(0x530), 0xFFFF_FFFF);
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F7000` (`d_basesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_806f7000() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8080_1EF0usize));
    let global_2 = read_u32(platform::rel(0x8080_1EF4usize));
    let global_3 = read_u32(platform::rel(0x8080_1EF8usize));
    let global_4 = read_u32(platform::rel(0x8080_1EFCusize));
    let global_5 = read_u32(platform::rel(0x8080_1F00usize));
    let global_6 = read_u32(platform::rel(0x8080_1F04usize));
    let global_7 = read_u32(platform::rel(0x8080_1F08usize));
    let global_8 = read_u32(platform::rel(0x8080_1F0Cusize));
    let global_9 = read_u32(platform::rel(0x8080_1F10usize));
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
    method_call(platform::rel(0x8082_EAF0u32), platform::rel(0x8080_1F5Cu32), platform::rel(0x8080_1F08u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_EAF0usize), platform::rel(0x8080_1FD8u32));
    write_u32(platform::rel(0x8082_EAFCusize), local_68);
    write_u32(platform::rel(0x8082_EB00usize), local_6c);
    write_u32(platform::rel(0x8082_EB04usize), local_70);
    write_u32(platform::rel(0x8082_EB08usize), local_5c);
    write_u32(platform::rel(0x8082_EB0Cusize), local_60);
    write_u32(platform::rel(0x8082_EB10usize), local_64);
    write_u32(platform::rel(0x8082_EB14usize), local_50);
    write_u32(platform::rel(0x8082_EB18usize), local_54);
    write_u32(platform::rel(0x8082_EB1Cusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_EAF0u32), platform::rel(0x806F_7280u32), platform::rel(0x8082_EAE0u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x8080_1F14usize));
    let global_11 = read_u32(platform::rel(0x8080_1F18usize));
    let global_12 = read_u32(platform::rel(0x8080_1F1Cusize));
    let global_13 = read_u32(platform::rel(0x8080_1F20usize));
    let global_14 = read_u32(platform::rel(0x8080_1F24usize));
    let global_15 = read_u32(platform::rel(0x8080_1F28usize));
    let global_16 = read_u32(platform::rel(0x8080_1F2Cusize));
    let global_17 = read_u32(platform::rel(0x8080_1F30usize));
    let global_18 = read_u32(platform::rel(0x8080_1F34usize));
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
    method_call(platform::rel(0x8082_EB30u32), platform::rel(0x8080_1F88u32), platform::rel(0x8080_1F2Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_EB30usize), platform::rel(0x8080_1FD8u32));
    write_u32(platform::rel(0x8082_EB3Cusize), local_44);
    write_u32(platform::rel(0x8082_EB40usize), local_48);
    write_u32(platform::rel(0x8082_EB44usize), local_4c);
    write_u32(platform::rel(0x8082_EB48usize), local_38);
    write_u32(platform::rel(0x8082_EB4Cusize), local_3c);
    write_u32(platform::rel(0x8082_EB50usize), local_40);
    write_u32(platform::rel(0x8082_EB54usize), local_2c);
    write_u32(platform::rel(0x8082_EB58usize), local_30);
    write_u32(platform::rel(0x8082_EB5Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_EB30u32), platform::rel(0x806F_7280u32), platform::rel(0x8082_EB20u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x8080_1F38usize));
    let global_20 = read_u32(platform::rel(0x8080_1F3Cusize));
    let global_21 = read_u32(platform::rel(0x8080_1F40usize));
    let global_22 = read_u32(platform::rel(0x8080_1F44usize));
    let global_23 = read_u32(platform::rel(0x8080_1F48usize));
    let global_24 = read_u32(platform::rel(0x8080_1F4Cusize));
    let global_25 = read_u32(platform::rel(0x8080_1F50usize));
    let global_26 = read_u32(platform::rel(0x8080_1F54usize));
    let global_27 = read_u32(platform::rel(0x8080_1F58usize));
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
    method_call(platform::rel(0x8082_EB70u32), platform::rel(0x8080_1FACu32), platform::rel(0x8080_1F50u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_EB70usize), platform::rel(0x8080_1FD8u32));
    write_u32(platform::rel(0x8082_EB7Cusize), local_20);
    write_u32(platform::rel(0x8082_EB80usize), local_24);
    write_u32(platform::rel(0x8082_EB84usize), local_28);
    write_u32(platform::rel(0x8082_EB88usize), local_14);
    write_u32(platform::rel(0x8082_EB8Cusize), local_18);
    write_u32(platform::rel(0x8082_EB90usize), local_1c);
    write_u32(platform::rel(0x8082_EB94usize), global_19);
    write_u32(platform::rel(0x8082_EB98usize), local_c);
    write_u32(platform::rel(0x8082_EB9Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8082_EB70u32), platform::rel(0x806F_7280u32), platform::rel(0x8082_EB60u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F72E0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806f72e0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806F7370` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806f7370(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806F74C0` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_806f74c0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F7760` (`d_basesNP`), 140 bytes.
pub unsafe fn step_through_800c1510_806f7760(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let field_4 = read_u32(this + 4);
    let chosen: f32;
    if field_4 & 1 != 0 {
        let field_56c = read_u32(this + 0x56C);
        let field_7f833d30 = read_f32(((field_56c << 2).wrapping_add(platform::rel(0x807C_C2D0u32))) as usize);
        chosen = -field_7f833d30;
    } else {
        let field_56c_2 = read_u32(this + 0x56C);
        let field_7f833d30_2 = read_f32(((field_56c_2 << 2).wrapping_add(platform::rel(0x807C_C2D0u32))) as usize);
        chosen = field_7f833d30_2;
    }
    write_f32(this + 0x58C, chosen);
    let method_call = platform::guest_fn!(0x800C_1510, fn(u32, f32) -> u32);
    method_call((this + 0x628) as u32, chosen);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F77F0` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_806f7830_806f77f0(arg3: u32) -> u32 {
    call1(platform::rel(0x806F_7830usize), arg3);
    call1(platform::rel(0x806F_80D0usize), arg3);
    let result_3 = call1(platform::rel(0x806F_8160usize), arg3);
    result_3
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x806F7910` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_806f7910(this: usize) -> u32 {
    let object_5b0 = read_u32(this + 0x5B0) as usize;
    let method = read_u32(object_5b0 + 0x14) as usize;
    call1(method, (this + 0x5B0) as u32);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F79B0` (`d_basesNP`), 144 bytes.
pub unsafe fn step_through_8023b300_806f79b0(this: usize, _arg4: u32, arg5: u32, arg6: u32) -> u32 {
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
    let result_2 = call2(0x802E_1AB4, chosen, platform::rel(0x8080_2068u32));
    let chosen_2: u32;
    if result_2 == 0 {
        let object_4 = read_u32(this + 4) as usize;
        let global = read_f32(platform::rel(0x807C_C2E0usize));
        let field_57c = read_f32(object_4 + 0x57C);
        write_f32(stack, field_57c);
        write_f32(stack + 4, global);
        write_f32(stack + 8, global);
        let method_call = platform::guest_fn!(0x8024_1A00, fn(u32, u32, f32) -> u32);
        let result_3 = method_call(arg5, stack as u32, field_57c);
        chosen_2 = result_3;
    } else {
        chosen_2 = result_2;
    }
    chosen_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F7B10` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f7b10() {
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x806F7B20` (`d_basesNP`), 56 bytes.
pub unsafe fn call_slot_d4_806f7b20(this: usize) -> u32 {
    let pointer = read_u32(platform::rel(0x8082_ED60usize)) as usize;
    if (pointer as u32) == 0 {
        return this as u32;
    }
    let field_e0 = u32::from(read_u8(pointer + 0xE0));
    if field_e0 == 0 {
        return this as u32;
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x8082_EBF0u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F7B60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f7b60() {
}

/// Stores 6 fields, starting at `+0x578`.
///
/// # Original (untabled)
/// - Address: `0x806F7B70` (`d_basesNP`), 56 bytes.
pub unsafe fn copy_into_578_806f7b70(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x807C_C2E4usize));
    let global_2 = read_f32(platform::rel(0x807C_C2F4usize));
    let global_3 = read_f32(platform::rel(0x807C_C2F8usize));
    write_u8(this + 0x578, 1);
    write_u8(this + 0x579, 1);
    write_u8(this + 0x57A, 0);
    write_f32(this + 0x580, global);
    write_f32(this + 0x584, global_2);
    write_f32(this + 0x588, global_3);
    global_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F7FA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f7fa0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F7FB0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f7fb0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F7FC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f7fc0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F7FD0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f7fd0() {
}

/// Calls `0x800A16A0`.
///
/// # Original (untabled)
/// - Address: `0x806F7FE0` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_800a16a0_806f7fe0(arg3: u32) -> u32 {
    let result = call1(0x800A_16A0, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F7FF0` (`d_basesNP`), 68 bytes.
pub unsafe fn step_through_800a1830_806f7ff0(this: usize) -> u32 {
    let object_5b0 = read_u32(this + 0x5B0) as usize;
    let method = read_u32(object_5b0 + 0x1C) as usize;
    call1(method, (this + 0x5B0) as u32);
    let result_2 = call1(0x800A_1830, this as u32);
    result_2
}

/// Calls `0x800A1820`.
///
/// # Original (untabled)
/// - Address: `0x806F8040` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_800a1820_806f8040(arg3: u32) -> u32 {
    let result = call1(0x800A_1820, arg3);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F8260` (`d_basesNP`), 248 bytes.
pub unsafe fn step_through_8015f9f0_806f8260(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x628) != 0 {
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
            call4(0x802D_CA98, arg3.wrapping_add(0x628), platform::rel(0x8060_1D10u32), 8, 7);
        }
        if arg3.wrapping_add(0x5F0) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x5F0), 0);
        }
        call2(0x8016_9D20, arg3.wrapping_add(0x5B0), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x590), 0xFFFF_FFFF);
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F8360` (`d_basesNP`), 852 bytes.
pub unsafe fn step_through_8015f7c0_806f8360() -> u32 {
    // The original's frame of 0xc0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 46]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8080_2368usize));
    let global_2 = read_u32(platform::rel(0x8080_236Cusize));
    let global_3 = read_u32(platform::rel(0x8080_2370usize));
    let global_4 = read_u32(platform::rel(0x8080_2374usize));
    let global_5 = read_u32(platform::rel(0x8080_2378usize));
    let global_6 = read_u32(platform::rel(0x8080_237Cusize));
    let global_7 = read_u32(platform::rel(0x8080_2380usize));
    let global_8 = read_u32(platform::rel(0x8080_2384usize));
    let global_9 = read_u32(platform::rel(0x8080_2388usize));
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
    method_call(platform::rel(0x8082_EBB0u32), platform::rel(0x8080_23F8u32), platform::rel(0x8080_2380u32), global_8, global_7, global_6, global_5, global_4);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_EBB0usize), platform::rel(0x8080_24E4u32));
    write_u32(platform::rel(0x8082_EBBCusize), local_8c);
    write_u32(platform::rel(0x8082_EBC0usize), local_90);
    write_u32(platform::rel(0x8082_EBC4usize), local_94);
    write_u32(platform::rel(0x8082_EBC8usize), local_80);
    write_u32(platform::rel(0x8082_EBCCusize), local_84);
    write_u32(platform::rel(0x8082_EBD0usize), local_88);
    write_u32(platform::rel(0x8082_EBD4usize), local_74);
    write_u32(platform::rel(0x8082_EBD8usize), local_78);
    write_u32(platform::rel(0x8082_EBDCusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_EBB0u32), platform::rel(0x806F_86C0u32), platform::rel(0x8082_EBA0u32), local_78, local_74, local_88, local_84, local_80);
    let global_10 = read_u32(platform::rel(0x8080_238Cusize));
    let global_11 = read_u32(platform::rel(0x8080_2390usize));
    let global_12 = read_u32(platform::rel(0x8080_2394usize));
    let global_13 = read_u32(platform::rel(0x8080_2398usize));
    let global_14 = read_u32(platform::rel(0x8080_239Cusize));
    let global_15 = read_u32(platform::rel(0x8080_23A0usize));
    let global_16 = read_u32(platform::rel(0x8080_23A4usize));
    let global_17 = read_u32(platform::rel(0x8080_23A8usize));
    let global_18 = read_u32(platform::rel(0x8080_23ACusize));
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
    method_call(platform::rel(0x8082_EBF0u32), platform::rel(0x8080_2428u32), platform::rel(0x8080_23A4u32), global_17, global_16, global_15, global_14, global_13);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_EBF0usize), platform::rel(0x8080_24E4u32));
    write_u32(platform::rel(0x8082_EBFCusize), local_68);
    write_u32(platform::rel(0x8082_EC00usize), local_6c);
    write_u32(platform::rel(0x8082_EC04usize), local_70);
    write_u32(platform::rel(0x8082_EC08usize), local_5c);
    write_u32(platform::rel(0x8082_EC0Cusize), local_60);
    write_u32(platform::rel(0x8082_EC10usize), local_64);
    write_u32(platform::rel(0x8082_EC14usize), local_50);
    write_u32(platform::rel(0x8082_EC18usize), local_54);
    write_u32(platform::rel(0x8082_EC1Cusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_EBF0u32), platform::rel(0x806F_86C0u32), platform::rel(0x8082_EBE0u32), local_54, local_50, local_64, local_60, local_5c);
    let global_19 = read_u32(platform::rel(0x8080_23B0usize));
    let global_20 = read_u32(platform::rel(0x8080_23B4usize));
    let global_21 = read_u32(platform::rel(0x8080_23B8usize));
    let global_22 = read_u32(platform::rel(0x8080_23BCusize));
    let global_23 = read_u32(platform::rel(0x8080_23C0usize));
    let global_24 = read_u32(platform::rel(0x8080_23C4usize));
    let global_25 = read_u32(platform::rel(0x8080_23C8usize));
    let global_26 = read_u32(platform::rel(0x8080_23CCusize));
    let global_27 = read_u32(platform::rel(0x8080_23D0usize));
    write_u32(stack + 0x24, global_19);
    write_u32(stack + 0x28, global_20);
    write_u32(stack + 0x2C, global_21);
    write_u32(stack + 0x30, global_22);
    write_u32(stack + 0x34, global_23);
    write_u32(stack + 0x38, global_24);
    write_u32(stack + 0x3C, global_25);
    write_u32(stack + 0x40, global_26);
    write_u32(stack + 0x44, global_27);
    let method_call = platform::guest_fn!(platform::rel(0x806F_8780usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_5 = method_call(platform::rel(0x8080_23C8u32), global_26, global_25, global_24, global_23, global_22, global_21, global_20);
    call2(0x8015_F7C0, platform::rel(0x8082_EC2Cu32), platform::rel(0x8080_2450u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_EC38usize), local_44);
    write_u32(platform::rel(0x8082_EC3Cusize), local_48);
    write_u32(platform::rel(0x8082_EC40usize), local_4c);
    write_u32(platform::rel(0x8082_EC44usize), local_38);
    write_u32(platform::rel(0x8082_EC48usize), local_3c);
    write_u32(platform::rel(0x8082_EC4Cusize), local_40);
    write_u32(platform::rel(0x8082_EC50usize), local_2c);
    write_u32(platform::rel(0x8082_EC54usize), local_30);
    write_u32(platform::rel(0x8082_EC58usize), local_34);
    write_u32(platform::rel(0x8082_EC2Cusize), platform::rel(0x8080_24B0u32));
    write_u32(platform::rel(0x8082_EC5Cusize), result_5);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_EC2Cu32), platform::rel(0x806F_8720u32), platform::rel(0x8082_EC20u32), platform::rel(0x8080_24B0u32), local_30, local_2c, local_40, local_3c);
    let global_28 = read_u32(platform::rel(0x8080_23D4usize));
    let global_29 = read_u32(platform::rel(0x8080_23D8usize));
    let global_30 = read_u32(platform::rel(0x8080_23DCusize));
    let global_31 = read_u32(platform::rel(0x8080_23E0usize));
    let global_32 = read_u32(platform::rel(0x8080_23E4usize));
    let global_33 = read_u32(platform::rel(0x8080_23E8usize));
    let global_34 = read_u32(platform::rel(0x8080_23ECusize));
    let global_35 = read_u32(platform::rel(0x8080_23F0usize));
    let global_36 = read_u32(platform::rel(0x8080_23F4usize));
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
    method_call(platform::rel(0x8082_EC70u32), platform::rel(0x8080_247Cu32), platform::rel(0x8080_23ECu32), global_35, global_34, global_33, global_32, global_31);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_EC70usize), platform::rel(0x8080_24E4u32));
    write_u32(platform::rel(0x8082_EC7Cusize), local_20);
    write_u32(platform::rel(0x8082_EC80usize), local_24);
    write_u32(platform::rel(0x8082_EC84usize), local_28);
    write_u32(platform::rel(0x8082_EC88usize), local_14);
    write_u32(platform::rel(0x8082_EC8Cusize), local_18);
    write_u32(platform::rel(0x8082_EC90usize), local_1c);
    write_u32(platform::rel(0x8082_EC94usize), local_8);
    write_u32(platform::rel(0x8082_EC98usize), local_c);
    write_u32(platform::rel(0x8082_EC9Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_9 = method_call(platform::rel(0x8082_EC70u32), platform::rel(0x806F_86C0u32), platform::rel(0x8082_EC60u32), local_c, local_8, local_1c, local_18, local_14);
    result_9
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F8790` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_806f8870_806f8790(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x806F_8870usize), field_30);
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
/// - Address: `0x806F89E0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806f89e0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806F8B30` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806f8b30() -> u32 {
    1
}

/// Calls `0x80162510`.
///
/// # Original (untabled)
/// - Address: `0x806F8B40` (`d_basesNP`), 68 bytes.
pub unsafe fn call_80162510_806f8b40() -> u32 {
    let global = read_u32(platform::rel(0x8082_ED60usize));
    if global != 0 {
        call1(0x8016_2510, global);
        write_u32(platform::rel(0x8082_ED60usize), 0);
    }
    1
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806F8C80` (`d_basesNP`), 100 bytes.
pub unsafe fn destroy_806f8c80(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            if arg3.wrapping_add(0x18) != 0 {
                call2(0x8015_F9F0, arg3.wrapping_add(0x18), 0);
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
/// - Address: `0x806F8CF0` (`d_basesNP`), 96 bytes.
pub unsafe fn destroy_806f8cf0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x18) != 0 {
            call2(0x8015_F9F0, arg3.wrapping_add(0x18), 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F8E30` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_8006c5c0_806f8e30(arg3: u32) -> u32 {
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
/// - Address: `0x806F8E70` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_10_806f8e70(this: usize) -> u32 {
    let object_a0 = read_u32(this + 0xA0) as usize;
    let method = read_u32(object_a0 + 0x10) as usize;
    call1(method, (this + 0xA0) as u32);
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x806F8EA0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_806f8ea0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Stores 2 fields, starting at `+0x70`.
///
/// # Original (untabled)
/// - Address: `0x806F8FD0` (`d_basesNP`), 52 bytes.
pub unsafe fn copy_into_70_806f8fd0(this: usize, arg4: u32) {
    if arg4 == 0xFFFF_FFFF {
        return;
    }
    let field_70 = u32::from(read_u8((((this as u32).wrapping_add(arg4.wrapping_mul(0xC))).wrapping_add(0x70)) as usize));
    if field_70 != 0 {
        return;
    }
    write_u8((((this as u32).wrapping_add(arg4.wrapping_mul(0xC))).wrapping_add(0x70)) as usize, 1);
    let field_e4 = read_u32(this + 0xE4);
    write_u32(this + 0xE4, field_e4.wrapping_add(1));
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806F9230` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_806f9230(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F9240` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f9240() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F93A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f93a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806F9600` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806f9600() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F9610` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800642b0_806f9610(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8006_42B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}
