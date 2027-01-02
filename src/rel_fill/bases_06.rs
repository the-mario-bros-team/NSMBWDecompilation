//! `d_basesNP` functions reached only through tables, translated from the listings by
//! script (straight-line code and forward branches). Regenerate instead of editing.

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{call1, call2, call3, call4, call5, call6, fadds, fsubs, read_f32, read_u16, read_u32, read_u8, write_f32, write_u16, write_u32, write_u8};
use crate::runtime::cpp::{ptmf_scall_target, Descriptor};
use super::fctiwz;

/// `lfs` widening of a single to a double register: bit-exact, so a
/// signalling NaN keeps its payload (the host `as f64` would quiet it).
#[inline]
fn lfs_f64(value: f32) -> f64 {
    if value.is_nan() {
        let bits = value.to_bits() as u64;
        f64::from_bits(((bits & 0x8000_0000) << 32) | 0x7FF0_0000_0000_0000 | ((bits & 0x007F_FFFF) << 29))
    } else {
        value as f64
    }
}

/// Writes fixed values, starting at `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x806B09B0` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_30_806b09b0() -> u32 {
    let pointer = read_u32(0x8042_9D40) as usize;
    write_u32(pointer + 0x30, 1);
    pointer as u32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B09D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b09d0() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806B09E0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_18_806b09e0(this: usize) -> u32 {
    let pointer = read_u32(0x8042_9D40) as usize;
    let field_30 = read_u32(pointer + 0x30);
    if field_30 != 0 {
        return this as u32;
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call2(method, (this + 0x394) as u32, platform::rel(0x8082_BFC8u32));
    result
}

/// Writes fixed values, starting at `+0x3D0`.
///
/// # Original (untabled)
/// - Address: `0x806B0A10` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_3d0_806b0a10(this: usize) {
    write_u32(this + 0x3D0, 0x78);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B0A20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b0a20() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806B0A30` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_18_806b0a30(this: usize) -> u32 {
    let field_3d0 = read_u32(this + 0x3D0);
    write_u32(this + 0x3D0, field_3d0.wrapping_sub(1));
    if (field_3d0.wrapping_sub(1) as i32) > 0 {
        return this as u32;
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call2(method, (this + 0x394) as u32, platform::rel(0x8082_C008u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B0AC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b0ac0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B0BA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b0ba0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B0C80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b0c80() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B0DB0` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800671b0_806b0db0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B0E10` (`d_basesNP`), 1388 bytes.
pub unsafe fn step_through_8015f7c0_806b0e10() -> u32 {
    // The original's frame of 0x120 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 70]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_4E48usize));
    let global_2 = read_u32(platform::rel(0x807F_4E4Cusize));
    let global_3 = read_u32(platform::rel(0x807F_4E50usize));
    let global_4 = read_u32(platform::rel(0x807F_4E54usize));
    let global_5 = read_u32(platform::rel(0x807F_4E58usize));
    let global_6 = read_u32(platform::rel(0x807F_4E5Cusize));
    let global_7 = read_u32(platform::rel(0x807F_4E60usize));
    let global_8 = read_u32(platform::rel(0x807F_4E64usize));
    let global_9 = read_u32(platform::rel(0x807F_4E68usize));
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
    method_call(platform::rel(0x8082_BF08u32), platform::rel(0x807F_4F44u32), platform::rel(0x807F_4E60u32), global_8, global_7, global_6, global_5, global_4);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x8082_BF08usize), platform::rel(0x807F_5020u32));
    write_u32(platform::rel(0x8082_BF14usize), local_f8);
    write_u32(platform::rel(0x8082_BF18usize), local_fc);
    write_u32(platform::rel(0x8082_BF1Cusize), local_100);
    write_u32(platform::rel(0x8082_BF20usize), local_ec);
    write_u32(platform::rel(0x8082_BF24usize), local_f0);
    write_u32(platform::rel(0x8082_BF28usize), local_f4);
    write_u32(platform::rel(0x8082_BF2Cusize), local_e0);
    write_u32(platform::rel(0x8082_BF30usize), local_e4);
    write_u32(platform::rel(0x8082_BF34usize), local_e8);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_BF08u32), platform::rel(0x806B_1380u32), platform::rel(0x8082_BEF8u32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_10 = read_u32(platform::rel(0x807F_4E6Cusize));
    let global_11 = read_u32(platform::rel(0x807F_4E70usize));
    let global_12 = read_u32(platform::rel(0x807F_4E74usize));
    let global_13 = read_u32(platform::rel(0x807F_4E78usize));
    let global_14 = read_u32(platform::rel(0x807F_4E7Cusize));
    let global_15 = read_u32(platform::rel(0x807F_4E80usize));
    let global_16 = read_u32(platform::rel(0x807F_4E84usize));
    let global_17 = read_u32(platform::rel(0x807F_4E88usize));
    let global_18 = read_u32(platform::rel(0x807F_4E8Cusize));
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
    method_call(platform::rel(0x8082_BF48u32), platform::rel(0x807F_4F60u32), platform::rel(0x807F_4E84u32), global_17, global_16, global_15, global_14, global_13);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x8082_BF48usize), platform::rel(0x807F_5020u32));
    write_u32(platform::rel(0x8082_BF54usize), local_d4);
    write_u32(platform::rel(0x8082_BF58usize), local_d8);
    write_u32(platform::rel(0x8082_BF5Cusize), local_dc);
    write_u32(platform::rel(0x8082_BF60usize), local_c8);
    write_u32(platform::rel(0x8082_BF64usize), local_cc);
    write_u32(platform::rel(0x8082_BF68usize), local_d0);
    write_u32(platform::rel(0x8082_BF6Cusize), local_bc);
    write_u32(platform::rel(0x8082_BF70usize), local_c0);
    write_u32(platform::rel(0x8082_BF74usize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_BF48u32), platform::rel(0x806B_1380u32), platform::rel(0x8082_BF38u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_19 = read_u32(platform::rel(0x807F_4E90usize));
    let global_20 = read_u32(platform::rel(0x807F_4E94usize));
    let global_21 = read_u32(platform::rel(0x807F_4E98usize));
    let global_22 = read_u32(platform::rel(0x807F_4E9Cusize));
    let global_23 = read_u32(platform::rel(0x807F_4EA0usize));
    let global_24 = read_u32(platform::rel(0x807F_4EA4usize));
    let global_25 = read_u32(platform::rel(0x807F_4EA8usize));
    let global_26 = read_u32(platform::rel(0x807F_4EACusize));
    let global_27 = read_u32(platform::rel(0x807F_4EB0usize));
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
    method_call(platform::rel(0x8082_BF88u32), platform::rel(0x807F_4F7Cu32), platform::rel(0x807F_4EA8u32), global_26, global_25, global_24, global_23, global_22);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x8082_BF88usize), platform::rel(0x807F_5020u32));
    write_u32(platform::rel(0x8082_BF94usize), local_b0);
    write_u32(platform::rel(0x8082_BF98usize), local_b4);
    write_u32(platform::rel(0x8082_BF9Cusize), local_b8);
    write_u32(platform::rel(0x8082_BFA0usize), local_a4);
    write_u32(platform::rel(0x8082_BFA4usize), local_a8);
    write_u32(platform::rel(0x8082_BFA8usize), local_ac);
    write_u32(platform::rel(0x8082_BFACusize), local_98);
    write_u32(platform::rel(0x8082_BFB0usize), local_9c);
    write_u32(platform::rel(0x8082_BFB4usize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_BF88u32), platform::rel(0x806B_1380u32), platform::rel(0x8082_BF78u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_28 = read_u32(platform::rel(0x807F_4EB4usize));
    let global_29 = read_u32(platform::rel(0x807F_4EB8usize));
    let global_30 = read_u32(platform::rel(0x807F_4EBCusize));
    let global_31 = read_u32(platform::rel(0x807F_4EC0usize));
    let global_32 = read_u32(platform::rel(0x807F_4EC4usize));
    let global_33 = read_u32(platform::rel(0x807F_4EC8usize));
    let global_34 = read_u32(platform::rel(0x807F_4ECCusize));
    let global_35 = read_u32(platform::rel(0x807F_4ED0usize));
    let global_36 = read_u32(platform::rel(0x807F_4ED4usize));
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
    method_call(platform::rel(0x8082_BFC8u32), platform::rel(0x807F_4FA0u32), platform::rel(0x807F_4ECCu32), global_35, global_34, global_33, global_32, global_31);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_BFC8usize), platform::rel(0x807F_5020u32));
    write_u32(platform::rel(0x8082_BFD4usize), local_8c);
    write_u32(platform::rel(0x8082_BFD8usize), local_90);
    write_u32(platform::rel(0x8082_BFDCusize), local_94);
    write_u32(platform::rel(0x8082_BFE0usize), local_80);
    write_u32(platform::rel(0x8082_BFE4usize), local_84);
    write_u32(platform::rel(0x8082_BFE8usize), local_88);
    write_u32(platform::rel(0x8082_BFECusize), local_74);
    write_u32(platform::rel(0x8082_BFF0usize), local_78);
    write_u32(platform::rel(0x8082_BFF4usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_BFC8u32), platform::rel(0x806B_1380u32), platform::rel(0x8082_BFB8u32), local_78, local_74, local_88, local_84, local_80);
    let global_37 = read_u32(platform::rel(0x807F_4ED8usize));
    let global_38 = read_u32(platform::rel(0x807F_4EDCusize));
    let global_39 = read_u32(platform::rel(0x807F_4EE0usize));
    let global_40 = read_u32(platform::rel(0x807F_4EE4usize));
    let global_41 = read_u32(platform::rel(0x807F_4EE8usize));
    let global_42 = read_u32(platform::rel(0x807F_4EECusize));
    let global_43 = read_u32(platform::rel(0x807F_4EF0usize));
    let global_44 = read_u32(platform::rel(0x807F_4EF4usize));
    let global_45 = read_u32(platform::rel(0x807F_4EF8usize));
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
    method_call(platform::rel(0x8082_C008u32), platform::rel(0x807F_4FC0u32), platform::rel(0x807F_4EF0u32), global_44, global_43, global_42, global_41, global_40);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_C008usize), platform::rel(0x807F_5020u32));
    write_u32(platform::rel(0x8082_C014usize), local_68);
    write_u32(platform::rel(0x8082_C018usize), local_6c);
    write_u32(platform::rel(0x8082_C01Cusize), local_70);
    write_u32(platform::rel(0x8082_C020usize), local_5c);
    write_u32(platform::rel(0x8082_C024usize), local_60);
    write_u32(platform::rel(0x8082_C028usize), local_64);
    write_u32(platform::rel(0x8082_C02Cusize), local_50);
    write_u32(platform::rel(0x8082_C030usize), local_54);
    write_u32(platform::rel(0x8082_C034usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_C008u32), platform::rel(0x806B_1380u32), platform::rel(0x8082_BFF8u32), local_54, local_50, local_64, local_60, local_5c);
    let global_46 = read_u32(platform::rel(0x807F_4EFCusize));
    let global_47 = read_u32(platform::rel(0x807F_4F00usize));
    let global_48 = read_u32(platform::rel(0x807F_4F04usize));
    let global_49 = read_u32(platform::rel(0x807F_4F08usize));
    let global_50 = read_u32(platform::rel(0x807F_4F0Cusize));
    let global_51 = read_u32(platform::rel(0x807F_4F10usize));
    let global_52 = read_u32(platform::rel(0x807F_4F14usize));
    let global_53 = read_u32(platform::rel(0x807F_4F18usize));
    let global_54 = read_u32(platform::rel(0x807F_4F1Cusize));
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
    method_call(platform::rel(0x8082_C048u32), platform::rel(0x807F_4FE0u32), platform::rel(0x807F_4F14u32), global_53, global_52, global_51, global_50, global_49);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_C048usize), platform::rel(0x807F_5020u32));
    write_u32(platform::rel(0x8082_C054usize), local_44);
    write_u32(platform::rel(0x8082_C058usize), local_48);
    write_u32(platform::rel(0x8082_C05Cusize), local_4c);
    write_u32(platform::rel(0x8082_C060usize), local_38);
    write_u32(platform::rel(0x8082_C064usize), local_3c);
    write_u32(platform::rel(0x8082_C068usize), local_40);
    write_u32(platform::rel(0x8082_C06Cusize), local_2c);
    write_u32(platform::rel(0x8082_C070usize), local_30);
    write_u32(platform::rel(0x8082_C074usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_C048u32), platform::rel(0x806B_1380u32), platform::rel(0x8082_C038u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_55 = read_u32(platform::rel(0x807F_4F20usize));
    let global_56 = read_u32(platform::rel(0x807F_4F24usize));
    let global_57 = read_u32(platform::rel(0x807F_4F28usize));
    let global_58 = read_u32(platform::rel(0x807F_4F2Cusize));
    let global_59 = read_u32(platform::rel(0x807F_4F30usize));
    let global_60 = read_u32(platform::rel(0x807F_4F34usize));
    let global_61 = read_u32(platform::rel(0x807F_4F38usize));
    let global_62 = read_u32(platform::rel(0x807F_4F3Cusize));
    let global_63 = read_u32(platform::rel(0x807F_4F40usize));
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
    method_call(platform::rel(0x8082_C088u32), platform::rel(0x807F_5000u32), platform::rel(0x807F_4F38u32), global_62, global_61, global_60, global_59, global_58);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_C088usize), platform::rel(0x807F_5020u32));
    write_u32(platform::rel(0x8082_C094usize), local_20);
    write_u32(platform::rel(0x8082_C098usize), local_24);
    write_u32(platform::rel(0x8082_C09Cusize), local_28);
    write_u32(platform::rel(0x8082_C0A0usize), local_14);
    write_u32(platform::rel(0x8082_C0A4usize), local_18);
    write_u32(platform::rel(0x8082_C0A8usize), local_1c);
    write_u32(platform::rel(0x8082_C0ACusize), global_55);
    write_u32(platform::rel(0x8082_C0B0usize), local_c);
    write_u32(platform::rel(0x8082_C0B4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_14 = method_call(platform::rel(0x8082_C088u32), platform::rel(0x806B_1380u32), platform::rel(0x8082_C078u32), local_c, global_55, local_1c, local_18, local_14);
    result_14
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B13E0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806b13e0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806B1470` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806b1470(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B15A0` (`d_basesNP`), 392 bytes.
pub unsafe fn step_through_806b1730_806b15a0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x464, field_4 & 1);
    call1(platform::rel(0x806B_1730usize), this as u32);
    let global = read_f32(platform::rel(0x807C_A938usize));
    let field_464 = read_u32(this + 0x464);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    let field_7f80af74 = read_u32(((field_464 << 2).wrapping_add(platform::rel(0x807F_508Cu32))) as usize);
    let result_2 = call2(0x8023_A190, (this + 0x3EC) as u32, field_7f80af74);
    write_u32(stack, result_2);
    call5(0x8016_5FD0, (this + 0x430) as u32, (this + 0x3F0) as u32, stack as u32, 0, 0);
    let object_3f0 = read_u32(this + 0x3F0) as usize;
    let method = read_u32(object_3f0 + 0x18) as usize;
    call2(method, (this + 0x3F0) as u32, (this + 0x430) as u32);
    let global_2 = read_f32(platform::rel(0x807C_A938usize));
    let method_call = platform::guest_fn!(0x8016_6310, fn(u32, u32, f32) -> u32);
    method_call((this + 0x430) as u32, 0, global_2);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x807C_A908u32));
    call1(0x8008_C330, (this + 0x148) as u32);
    let field_464_2 = read_u32(this + 0x464);
    write_u32(this + 0x46C, 0);
    write_u32(this + 0x468, 0);
    if field_464_2 == 0 {
        let global_3 = read_f32(platform::rel(0x807C_A93Cusize));
        let global_4 = read_f32(platform::rel(0x807C_A940usize));
        write_f32(this + 0x16C, global_3);
        write_f32(this + 0x170, global_3);
        write_f32(this + 0x318, global_4);
        write_f32(this + 0x31C, global_4);
        let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, f32) -> u32);
        method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x807C_A8E8u32), 0, 0, global_3);
        let object_394 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394 + 0x18) as usize;
        call2(method_2, (this + 0x394) as u32, platform::rel(0x8082_C0C8u32));
    } else {
        let global_5 = read_f32(platform::rel(0x807C_A944usize));
        let global_6 = read_f32(platform::rel(0x807C_A948usize));
        write_f32(this + 0x16C, global_5);
        write_f32(this + 0x170, global_5);
        write_f32(this + 0x318, global_6);
        write_f32(this + 0x31C, global_6);
        let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, f32) -> u32);
        method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x807C_A8F8u32), 0, 0, global_5);
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_3 = read_u32(object_394_2 + 0x18) as usize;
        call2(method_3, (this + 0x394) as u32, platform::rel(0x8082_C108u32));
    }
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x806B1920` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_806b1920(this: usize) -> u32 {
    let object_3f0 = read_u32(this + 0x3F0) as usize;
    let method = read_u32(object_3f0 + 0x14) as usize;
    call1(method, (this + 0x3F0) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B1950` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b1950() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806B1960` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806b1960() -> u32 {
    1
}

/// Stores 20 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806B1F20` (`d_basesNP`), 224 bytes.
pub unsafe fn copy_into_0_806b1f20(this: usize, _arg4: u32, _arg5: u32, _arg6: u32, _arg7: u32, _arg8: u32, arg9: u32) -> f32 {
    let global = u32::from(read_u8(platform::rel(0x8082_C141usize)));
    if (global as i8 as u32) == 0 {
        write_u16(platform::rel(0x8082_C148usize), 0x200);
        write_u16(platform::rel(0x8082_C14Ausize), 0xAA);
        write_u16(platform::rel(0x8082_C14Cusize), 0x40);
        write_u16(platform::rel(0x8082_C14Eusize), 0x200);
        write_u16(platform::rel(0x8082_C150usize), 0xFF56);
        write_u16(platform::rel(0x8082_C152usize), 0xFFC0);
        write_u16(platform::rel(0x8082_C154usize), 0x300);
        write_u16(platform::rel(0x8082_C156usize), 0xFF);
        write_u16(platform::rel(0x8082_C158usize), 0x40);
        write_u16(platform::rel(0x8082_C15Ausize), 0x300);
        write_u16(platform::rel(0x8082_C15Cusize), 0xFF01);
        write_u16(platform::rel(0x8082_C15Eusize), 0xFFC0);
        write_u8(platform::rel(0x8082_C141usize), 1);
    }
    let global_2 = read_u32(platform::rel(0x8082_C160usize));
    let global_3 = read_f32(platform::rel(0x807C_A94Cusize));
    let field_4 = read_u32(this + 4);
    write_f32(this + 0xE8, global_3);
    let field_7f7d3eb8 = read_u16(global_2.wrapping_mul(6).wrapping_add(platform::rel(0x8082_C148u32)) as usize) as i16 as u32;
    let field_7f7d3eb6 = read_u16(global_2.wrapping_mul(6).wrapping_add(platform::rel(0x8082_C14Au32)) as usize) as i16 as u32;
    let field_7f835728 = read_f32(((field_4.rotate_left(30) & 0xC).wrapping_add(platform::rel(0x807C_A8D8u32))) as usize);
    let field_7f7d3eb4 = read_u16(global_2.wrapping_mul(6).wrapping_add(platform::rel(0x8082_C14Cu32)) as usize) as i16 as u32;
    write_f32(this + 0xEC, field_7f835728);
    write_f32(this + 0xF0, global_3);
    write_u16(this + 0x45C, field_7f7d3eb8 as u16);
    write_u16(this + 0x45E, field_7f7d3eb6 as u16);
    write_u16(this + 0x460, field_7f7d3eb4 as u16);
    write_u32(platform::rel(0x8082_C160usize), global_2.wrapping_add(1) & 3);
    field_7f835728
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B2000` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b2000() {
}

/// Stores 20 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806B2140` (`d_basesNP`), 224 bytes.
pub unsafe fn copy_into_0_806b2140(this: usize, _arg4: u32, _arg5: u32, _arg6: u32, _arg7: u32, _arg8: u32, arg9: u32) -> f32 {
    let global = u32::from(read_u8(platform::rel(0x8082_C164usize)));
    if (global as i8 as u32) == 0 {
        write_u16(platform::rel(0x8082_C168usize), 0x200);
        write_u16(platform::rel(0x8082_C16Ausize), 0xAA);
        write_u16(platform::rel(0x8082_C16Cusize), 0x40);
        write_u16(platform::rel(0x8082_C16Eusize), 0x200);
        write_u16(platform::rel(0x8082_C170usize), 0xFF56);
        write_u16(platform::rel(0x8082_C172usize), 0xFFC0);
        write_u16(platform::rel(0x8082_C174usize), 0x280);
        write_u16(platform::rel(0x8082_C176usize), 0xCC);
        write_u16(platform::rel(0x8082_C178usize), 0x40);
        write_u16(platform::rel(0x8082_C17Ausize), 0x280);
        write_u16(platform::rel(0x8082_C17Cusize), 0xFF34);
        write_u16(platform::rel(0x8082_C17Eusize), 0xFFC0);
        write_u8(platform::rel(0x8082_C164usize), 1);
    }
    let global_2 = read_u32(platform::rel(0x8082_C180usize));
    let global_3 = read_f32(platform::rel(0x807C_A94Cusize));
    let field_4 = read_u32(this + 4);
    write_f32(this + 0xE8, global_3);
    let field_7f7d3e98 = read_u16(global_2.wrapping_mul(6).wrapping_add(platform::rel(0x8082_C168u32)) as usize) as i16 as u32;
    let field_7f7d3e96 = read_u16(global_2.wrapping_mul(6).wrapping_add(platform::rel(0x8082_C16Au32)) as usize) as i16 as u32;
    let field_7f835728 = read_f32(((field_4.rotate_left(30) & 0xC).wrapping_add(platform::rel(0x807C_A8D8u32))) as usize);
    let field_7f7d3e94 = read_u16(global_2.wrapping_mul(6).wrapping_add(platform::rel(0x8082_C16Cu32)) as usize) as i16 as u32;
    write_f32(this + 0xEC, field_7f835728);
    write_f32(this + 0xF0, global_3);
    write_u16(this + 0x45C, field_7f7d3e98 as u16);
    write_u16(this + 0x45E, field_7f7d3e96 as u16);
    write_u16(this + 0x460, field_7f7d3e94 as u16);
    write_u32(platform::rel(0x8082_C180usize), global_2.wrapping_add(1) & 3);
    field_7f835728
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B2220` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b2220() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B2610` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806b2610(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806B26A0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806b26a0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B27C0` (`d_basesNP`), 196 bytes.
pub unsafe fn step_through_80096300_806b27c0(this: usize, arg4: usize) -> u32 {
    let object_4 = read_u32(arg4 + 4) as usize;
    let field_38c = u32::from(read_u8(object_4 + 0x38C));
    let chosen: u32;
    if field_38c.wrapping_add(0xFF) & 0xFF <= 1 {
        let object_4_2 = read_u32(this + 4) as usize;
        let field_b0 = read_f32(object_4_2 + 0xB0);
        let method_call = platform::guest_fn!(0x8009_6300, fn(u32, u32, f32) -> u32);
        let result = method_call(this as u32, field_38c, field_b0);
        let chosen_2: u32;
        if result == 0 {
            let object_60 = read_u32(object_4 + 0x60) as usize;
            let method = read_u32(object_60 + 0x3F0) as usize;
            let result_2 = call1(method, object_4 as u32);
            let chosen_3: u32;
            if result_2 != 0 {
                let field_50b = u32::from(read_u8(object_4_2 + 0x50B));
                if field_50b == 0 {
                    return result_2;
                }
                let result_3 = call2(platform::rel(0x806B_2930usize), object_4_2 as u32, (object_4_2 + 0xAC) as u32);
                chosen_3 = result_3;
            } else {
                let field_2c = u32::from(read_u8(arg4 + 0x2C));
                let chosen_4: u32;
                if field_2c != 1 {
                    let object_60_2 = read_u32(object_4 + 0x60) as usize;
                    let method_2 = read_u32(object_60_2 + 0x3F4) as usize;
                    let result_4 = call3(method_2, object_4 as u32, object_4_2 as u32, 0);
                    chosen_4 = result_4;
                } else {
                    chosen_4 = result_2;
                }
                chosen_3 = chosen_4;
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

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806B29F0` (`d_basesNP`), 24 bytes.
pub unsafe fn call_slot_18_806b29f0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call2(method, (this + 0x394) as u32, platform::rel(0x8082_C218u32));
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B2A10` (`d_basesNP`), 160 bytes.
pub unsafe fn step_through_8006d090_806b2a10(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_A9F4usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, platform::rel(0x807C_A9A4u32), 0, 0);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x807C_A980u32));
    call1(0x8008_C330, (this + 0x148) as u32);
    write_u8(this + 0x36D, 0);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call2(method, (this + 0x394) as u32, platform::rel(0x8082_C198u32));
    1
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x806B2B80` (`d_basesNP`), 24 bytes.
pub unsafe fn copy_into_e8_806b2b80(this: usize) {
    let global = read_f32(platform::rel(0x807C_A9F8usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B2BA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b2ba0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B2DE0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b2de0() {
}

/// Calls the virtual method in slot `+0x98`.
///
/// # Original (untabled)
/// - Address: `0x806B2EF0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_98_806b2ef0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x98) as usize;
    let result = call1(method, this as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B2F00` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b2f00() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B2F10` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b2f10() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B2F20` (`d_basesNP`), 148 bytes.
pub unsafe fn step_through_8016d4b0_806b2f20(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x3DC) as u32) != 0 {
            write_u32(this + 0x3DC, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x3DC) as u32, 0x8032_9958);
            if ((this + 0x3DC) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x3DC) as u32, 0);
            }
        }
        call2(0x8006_71B0, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B2FC0` (`d_basesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_806b2fc0() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_5398usize));
    let global_2 = read_u32(platform::rel(0x807F_539Cusize));
    let global_3 = read_u32(platform::rel(0x807F_53A0usize));
    let global_4 = read_u32(platform::rel(0x807F_53A4usize));
    let global_5 = read_u32(platform::rel(0x807F_53A8usize));
    let global_6 = read_u32(platform::rel(0x807F_53ACusize));
    let global_7 = read_u32(platform::rel(0x807F_53B0usize));
    let global_8 = read_u32(platform::rel(0x807F_53B4usize));
    let global_9 = read_u32(platform::rel(0x807F_53B8usize));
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
    method_call(platform::rel(0x8082_C198u32), platform::rel(0x807F_5408u32), platform::rel(0x807F_53B0u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_C198usize), platform::rel(0x807F_5468u32));
    write_u32(platform::rel(0x8082_C1A4usize), local_68);
    write_u32(platform::rel(0x8082_C1A8usize), local_6c);
    write_u32(platform::rel(0x8082_C1ACusize), local_70);
    write_u32(platform::rel(0x8082_C1B0usize), local_5c);
    write_u32(platform::rel(0x8082_C1B4usize), local_60);
    write_u32(platform::rel(0x8082_C1B8usize), local_64);
    write_u32(platform::rel(0x8082_C1BCusize), local_50);
    write_u32(platform::rel(0x8082_C1C0usize), local_54);
    write_u32(platform::rel(0x8082_C1C4usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_C198u32), platform::rel(0x806B_3240u32), platform::rel(0x8082_C188u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x807F_53BCusize));
    let global_11 = read_u32(platform::rel(0x807F_53C0usize));
    let global_12 = read_u32(platform::rel(0x807F_53C4usize));
    let global_13 = read_u32(platform::rel(0x807F_53C8usize));
    let global_14 = read_u32(platform::rel(0x807F_53CCusize));
    let global_15 = read_u32(platform::rel(0x807F_53D0usize));
    let global_16 = read_u32(platform::rel(0x807F_53D4usize));
    let global_17 = read_u32(platform::rel(0x807F_53D8usize));
    let global_18 = read_u32(platform::rel(0x807F_53DCusize));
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
    method_call(platform::rel(0x8082_C1D8u32), platform::rel(0x807F_5428u32), platform::rel(0x807F_53D4u32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_C1D8usize), platform::rel(0x807F_5468u32));
    write_u32(platform::rel(0x8082_C1E4usize), local_44);
    write_u32(platform::rel(0x8082_C1E8usize), local_48);
    write_u32(platform::rel(0x8082_C1ECusize), local_4c);
    write_u32(platform::rel(0x8082_C1F0usize), local_38);
    write_u32(platform::rel(0x8082_C1F4usize), local_3c);
    write_u32(platform::rel(0x8082_C1F8usize), local_40);
    write_u32(platform::rel(0x8082_C1FCusize), local_2c);
    write_u32(platform::rel(0x8082_C200usize), local_30);
    write_u32(platform::rel(0x8082_C204usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_C1D8u32), platform::rel(0x806B_3240u32), platform::rel(0x8082_C1C8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x807F_53E0usize));
    let global_20 = read_u32(platform::rel(0x807F_53E4usize));
    let global_21 = read_u32(platform::rel(0x807F_53E8usize));
    let global_22 = read_u32(platform::rel(0x807F_53ECusize));
    let global_23 = read_u32(platform::rel(0x807F_53F0usize));
    let global_24 = read_u32(platform::rel(0x807F_53F4usize));
    let global_25 = read_u32(platform::rel(0x807F_53F8usize));
    let global_26 = read_u32(platform::rel(0x807F_53FCusize));
    let global_27 = read_u32(platform::rel(0x807F_5400usize));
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
    method_call(platform::rel(0x8082_C218u32), platform::rel(0x807F_5448u32), platform::rel(0x807F_53F8u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_C218usize), platform::rel(0x807F_5468u32));
    write_u32(platform::rel(0x8082_C224usize), local_20);
    write_u32(platform::rel(0x8082_C228usize), local_24);
    write_u32(platform::rel(0x8082_C22Cusize), local_28);
    write_u32(platform::rel(0x8082_C230usize), local_14);
    write_u32(platform::rel(0x8082_C234usize), local_18);
    write_u32(platform::rel(0x8082_C238usize), local_1c);
    write_u32(platform::rel(0x8082_C23Cusize), global_19);
    write_u32(platform::rel(0x8082_C240usize), local_c);
    write_u32(platform::rel(0x8082_C244usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8082_C218u32), platform::rel(0x806B_3240u32), platform::rel(0x8082_C208u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B32A0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806b32a0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806B3330` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806b3330(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B3520` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b3520() {
}

/// Calls `0x800BCA60`.
///
/// # Original (untabled)
/// - Address: `0x806B41B0` (`d_basesNP`), 52 bytes.
pub unsafe fn call_800bca60_806b41b0(this: usize) -> u32 {
    let field_512 = read_u16(this + 0x512) as i16 as u32;
    call4(0x800B_CA60, (this + 0x524) as u32, (this + 0x132C) as u32, (this + 0x7C) as u32, field_512);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B41F0` (`d_basesNP`), 72 bytes.
pub unsafe fn step_through_806b3960_806b41f0(this: usize) -> u32 {
    let result = call1(platform::rel(0x806B_3960usize), this as u32);
    let result_2 = call1(0x8016_A5D0, result);
    let field_3e8 = read_u32(this + 0x3E8);
    if field_3e8 != result_2 {
        call1(0x800B_CB70, (this + 0x524) as u32);
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B4240` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b4240() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B4250` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b4250() {
}

/// Stores to `+0x1356`.
///
/// # Original (untabled)
/// - Address: `0x806B4260` (`d_basesNP`), 20 bytes.
pub unsafe fn set_1356_806b4260(this: usize) {
    let field_1356 = u32::from(read_u16(this + 0x1356));
    let field_1354 = u32::from(read_u16(this + 0x1354));
    write_u16(this + 0x1356, field_1356.wrapping_add(field_1354) as u16);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B4280` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b4280() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B4290` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b4290() {
}

/// Calls `0x806B3BE0`.
///
/// # Original (untabled)
/// - Address: `0x806B42A0` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_806b3be0_806b42a0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x806B_3BE0usize), arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B42B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b42b0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B42C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b42c0() {
}

/// Calls `0x8000D930`.
///
/// # Original (untabled)
/// - Address: `0x806B4320` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_8000d930_806b4320(arg3: u32) -> u32 {
    let result = call1(0x8000_D930, arg3);
    result
}

/// Calls `0x8000D930`.
///
/// # Original (untabled)
/// - Address: `0x806B4330` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_8000d930_806b4330(arg3: u32) -> u32 {
    let result = call1(0x8000_D930, arg3);
    result
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B4340` (`d_basesNP`), 300 bytes.
pub unsafe fn step_through_802dca98_806b4340(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x524) != 0 {
            if arg3.wrapping_add(0x1254) != 0 {
                call4(0x802D_CA98, arg3.wrapping_add(0x1254), 0x8016_9D20, 0x40, 3);
            }
            if arg3.wrapping_add(0x528) != 0 {
                call4(0x802D_CA98, arg3.wrapping_add(0x1234), platform::rel(0x8060_1D10u32), 8, 3);
                call4(0x802D_CA98, arg3.wrapping_add(0x11C8), platform::rel(0x806B_3530u32), 0xC, 9);
                if arg3.wrapping_add(0x528) != 0 {
                    call4(0x802D_CA98, arg3.wrapping_add(0x1160), platform::rel(0x8060_1D10u32), 8, 9);
                    if arg3.wrapping_add(0x528) != 0 {
                        call4(0x802D_CA98, arg3.wrapping_add(0x558), platform::rel(0x806B_3530u32), 0xC, 0x100);
                        if arg3.wrapping_add(0x528) != 0 {
                            if arg3.wrapping_add(0x528) != 0 {
                                call2(0x8016_A030, arg3.wrapping_add(0x528), 0);
                            }
                        }
                    }
                }
            }
        }
        call4(0x802D_CA98, arg3.wrapping_add(0x3F0), platform::rel(0x8066_91D0u32), 0x60, 3);
        call2(0x8006_9060, arg3.wrapping_add(0x3D4), 0xFFFF_FFFF);
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B4470` (`d_basesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_806b4470() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_5630usize));
    let global_2 = read_u32(platform::rel(0x807F_5634usize));
    let global_3 = read_u32(platform::rel(0x807F_5638usize));
    let global_4 = read_u32(platform::rel(0x807F_563Cusize));
    let global_5 = read_u32(platform::rel(0x807F_5640usize));
    let global_6 = read_u32(platform::rel(0x807F_5644usize));
    let global_7 = read_u32(platform::rel(0x807F_5648usize));
    let global_8 = read_u32(platform::rel(0x807F_564Cusize));
    let global_9 = read_u32(platform::rel(0x807F_5650usize));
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
    method_call(platform::rel(0x8082_C258u32), platform::rel(0x807F_569Cu32), platform::rel(0x807F_5648u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_C258usize), platform::rel(0x807F_5704u32));
    write_u32(platform::rel(0x8082_C264usize), local_68);
    write_u32(platform::rel(0x8082_C268usize), local_6c);
    write_u32(platform::rel(0x8082_C26Cusize), local_70);
    write_u32(platform::rel(0x8082_C270usize), local_5c);
    write_u32(platform::rel(0x8082_C274usize), local_60);
    write_u32(platform::rel(0x8082_C278usize), local_64);
    write_u32(platform::rel(0x8082_C27Cusize), local_50);
    write_u32(platform::rel(0x8082_C280usize), local_54);
    write_u32(platform::rel(0x8082_C284usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_C258u32), platform::rel(0x806B_46F0u32), platform::rel(0x8082_C248u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x807F_5654usize));
    let global_11 = read_u32(platform::rel(0x807F_5658usize));
    let global_12 = read_u32(platform::rel(0x807F_565Cusize));
    let global_13 = read_u32(platform::rel(0x807F_5660usize));
    let global_14 = read_u32(platform::rel(0x807F_5664usize));
    let global_15 = read_u32(platform::rel(0x807F_5668usize));
    let global_16 = read_u32(platform::rel(0x807F_566Cusize));
    let global_17 = read_u32(platform::rel(0x807F_5670usize));
    let global_18 = read_u32(platform::rel(0x807F_5674usize));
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
    method_call(platform::rel(0x8082_C298u32), platform::rel(0x807F_56BCu32), platform::rel(0x807F_566Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_C298usize), platform::rel(0x807F_5704u32));
    write_u32(platform::rel(0x8082_C2A4usize), local_44);
    write_u32(platform::rel(0x8082_C2A8usize), local_48);
    write_u32(platform::rel(0x8082_C2ACusize), local_4c);
    write_u32(platform::rel(0x8082_C2B0usize), local_38);
    write_u32(platform::rel(0x8082_C2B4usize), local_3c);
    write_u32(platform::rel(0x8082_C2B8usize), local_40);
    write_u32(platform::rel(0x8082_C2BCusize), local_2c);
    write_u32(platform::rel(0x8082_C2C0usize), local_30);
    write_u32(platform::rel(0x8082_C2C4usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_C298u32), platform::rel(0x806B_46F0u32), platform::rel(0x8082_C288u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x807F_5678usize));
    let global_20 = read_u32(platform::rel(0x807F_567Cusize));
    let global_21 = read_u32(platform::rel(0x807F_5680usize));
    let global_22 = read_u32(platform::rel(0x807F_5684usize));
    let global_23 = read_u32(platform::rel(0x807F_5688usize));
    let global_24 = read_u32(platform::rel(0x807F_568Cusize));
    let global_25 = read_u32(platform::rel(0x807F_5690usize));
    let global_26 = read_u32(platform::rel(0x807F_5694usize));
    let global_27 = read_u32(platform::rel(0x807F_5698usize));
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
    method_call(platform::rel(0x8082_C2D8u32), platform::rel(0x807F_56E0u32), platform::rel(0x807F_5690u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_C2D8usize), platform::rel(0x807F_5704u32));
    write_u32(platform::rel(0x8082_C2E4usize), local_20);
    write_u32(platform::rel(0x8082_C2E8usize), local_24);
    write_u32(platform::rel(0x8082_C2ECusize), local_28);
    write_u32(platform::rel(0x8082_C2F0usize), local_14);
    write_u32(platform::rel(0x8082_C2F4usize), local_18);
    write_u32(platform::rel(0x8082_C2F8usize), local_1c);
    write_u32(platform::rel(0x8082_C2FCusize), global_19);
    write_u32(platform::rel(0x8082_C300usize), local_c);
    write_u32(platform::rel(0x8082_C304usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8082_C2D8u32), platform::rel(0x806B_46F0u32), platform::rel(0x8082_C2C8u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B4750` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806b4750(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806B47E0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806b47e0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Stores 2 fields, starting at `+0x392`.
///
/// # Original (untabled)
/// - Address: `0x806B48C0` (`d_basesNP`), 32 bytes.
pub unsafe fn copy_into_392_806b48c0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u16(this + 0x392, (((field_4 << 26) as i32 >> 20) as u32) as u16);
    write_u8(this + 0x396, (field_4 >> 28) as u8);
    1
}

/// Stores to `+0x394`.
///
/// # Original (untabled)
/// - Address: `0x806B48E0` (`d_basesNP`), 24 bytes.
pub unsafe fn set_394_806b48e0(this: usize) -> u32 {
    let field_394 = u32::from(read_u16(this + 0x394));
    let field_392 = u32::from(read_u16(this + 0x392));
    write_u16(this + 0x394, field_394.wrapping_add(field_392) as u16);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B4900` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800642b0_806b4900(arg3: u32, arg4: u32) {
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
/// - Address: `0x806B4960` (`d_basesNP`), 164 bytes.
pub unsafe fn create_806b4960() -> u32 {
    let result = call1(0x8016_28C0, 0x6F8);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807F_5880u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x807F_5880u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
        call1(0x8016_8D10, result.wrapping_add(0x584));
        write_u32(result.wrapping_add(0x584) as usize, platform::rel(0x807E_3E98u32));
        call2(0x8007_F7A0, result.wrapping_add(0x5E0), platform::rel(0x807E_3E98u32));
        write_u32(result.wrapping_add(0x6CC) as usize, 0);
        write_u32(result.wrapping_add(0x6D0) as usize, 0);
        call1(0x800E_8130, result.wrapping_add(0x6DC));
    }
    result
}

/// Calls the virtual method in slot `+0x284`.
///
/// # Original (untabled)
/// - Address: `0x806B4DC0` (`d_basesNP`), 56 bytes.
pub unsafe fn call_slot_284_806b4dc0(this: usize) -> f32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x284) as usize;
    // The method's result is `f1`, not `r3`.
    // 0x806B4DE8: `fmuls f1, f0, f1` takes the method's raw double `f1`.
    let result = platform::guest_fn!(method, fn(u32) -> f64)(this as u32);
    let global = read_f32(platform::rel(0x807C_AAA8usize));
    platform::fmuls(f64::from(global), result)
}

/// Computes a result from memory.
///
/// # Original (untabled)
/// - Address: `0x806B4E00` (`d_basesNP`), 20 bytes.
pub unsafe fn query_0_806b4e00(this: usize) -> f32 {
    let field_6c8 = read_f32(this + 0x6C8);
    let global = read_f32(platform::rel(0x807C_AA70usize));
    (f64::from(field_6c8) * f64::from(global)) as f32
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B4E20` (`d_basesNP`), 80 bytes.
pub unsafe fn step_through_8007f900_806b4e20(this: usize) -> u32 {
    write_u32(this + 0x6CC, 1);
    write_u32(this + 0x6D0, 1);
    call1(0x8007_F900, (this + 0x5E0) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2B4) as usize;
    let result_2 = call1(method, this as u32);
    result_2
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806B4E70` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_806b4e70() -> f32 {
    let global = read_f32(platform::rel(0x807C_AA7Cusize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806B4E80` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_806b4e80() -> f32 {
    let global = read_f32(platform::rel(0x807C_AA80usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806B4E90` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_806b4e90() -> f32 {
    let global = read_f32(platform::rel(0x807C_AA8Cusize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806B4EA0` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_806b4ea0() -> f32 {
    let global = read_f32(platform::rel(0x807C_AA90usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806B4EB0` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_806b4eb0() -> f32 {
    let global = read_f32(platform::rel(0x807C_AA94usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806B4F30` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_806b4f30() -> f32 {
    let global = read_f32(platform::rel(0x807C_AA98usize));
    global
}

/// Computes a result from memory.
///
/// # Original (untabled)
/// - Address: `0x806B4F50` (`d_basesNP`), 48 bytes.
pub unsafe fn query_e8_806b4f50(this: usize) -> u32 {
    // The original's frame of 0x10 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_AAACusize));
    let field_e8 = read_f32(this + 0xE8);
    write_u32(stack + 4, fctiwz((f64::from(global) * f64::from(field_e8)) as f32));
    let local_c = read_u32(stack + 4);
    0u32.wrapping_sub(local_c) as i16 as u32
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806B4F80` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_806b4f80() -> f32 {
    let global = read_f32(platform::rel(0x807C_AA84usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806B5060` (`d_basesNP`), 12 bytes.
pub unsafe fn get_0_806b5060() -> f32 {
    let global = read_f32(platform::rel(0x807C_AA68usize));
    global
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B5070` (`d_basesNP`), 256 bytes.
pub unsafe fn step_through_80168400_806b5070(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call1(0x8016_8400, (this + 0x544) as u32);
    write_u32(stack, result);
    let result_2 = call2(0x8023_B200, stack as u32, platform::rel(0x807F_5838u32));
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2F8) as usize;
    call1(method, this as u32);
    let chosen: u32;
    if result_2 != 0 {
        let field_c = read_u32(result_2.wrapping_add(0xC) as usize);
        chosen = field_c;
    } else {
        chosen = 0;
    }
    call3(0x8016_8230, (this + 0x544) as u32, chosen, (stack + 0x10) as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0x2B0) as usize;
    let method_call = platform::guest_fn!(method_2, fn(u32) -> f32);
    let result_5 = method_call(this as u32);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_3 + 0x2B0) as usize;
    let method_call = platform::guest_fn!(method_3, fn(u32) -> f32);
    let result_6 = method_call(this as u32);
    let object_60_4 = read_u32(this + 0x60) as usize;
    let method_4 = read_u32(object_60_4 + 0x2B0) as usize;
    let method_call = platform::guest_fn!(method_4, fn(u32) -> f32);
    let result_7 = method_call(this as u32);
    write_f32(stack + 4, result_7);
    write_f32(stack + 8, result_6);
    write_f32(stack + 0xC, result_5);
    let result_8 = call5(0x8016_C890, platform::rel(0x807F_5844u32), 0, (stack + 0x10) as u32, 0, (stack + 4) as u32);
    result_8
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806B5170` (`d_basesNP`), 12 bytes.
pub unsafe fn get_0_806b5170() -> f32 {
    let global = read_f32(platform::rel(0x807C_AA68usize));
    global
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B54D0` (`d_basesNP`), 116 bytes.
pub unsafe fn step_through_8007fb80_806b54d0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x288) as usize;
    let method_call = platform::guest_fn!(method, fn(u32) -> f32);
    let result = method_call(this as u32);
    let global = read_f32(platform::rel(0x807C_AA64usize));
    let field_38f = u32::from(read_u8(this + 0x38F));
    let method_call = platform::guest_fn!(0x8007_FB80, fn(u32, u32, u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    let result_2 = method_call((this + 0x5E0) as u32, this as u32, platform::rel(0x806B_4A10u32), platform::rel(0x806B_4B20u32), platform::rel(0x806B_4BA0u32), 1, field_38f, global, global, result);
    result_2
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B5550` (`d_basesNP`), 172 bytes.
pub unsafe fn step_through_800690c0_806b5550(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8037_7C48);
    call5(0x8006_90C0, (this + 0x524) as u32, 0xFFFF_FFFF, global, 0, 0x20);
    let global_2 = read_u32(0x8042_A038);
    let result_2 = call3(0x800D_F180, global_2.wrapping_add(4), platform::rel(0x807F_5868u32), platform::rel(0x807F_5858u32));
    write_u32(this + 0x540, result_2);
    let result_3 = call2(0x8023_9E30, (this + 0x540) as u32, platform::rel(0x807F_5838u32));
    write_u32(stack, result_3);
    call6(0x8016_9D90, (this + 0x544) as u32, stack as u32, (this + 0x524) as u32, 0x20, 1, 0);
    call1(0x8006_4C00, (this + 0x544) as u32);
    let result_6 = call1(0x8006_90E0, (this + 0x524) as u32);
    result_6
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B5600` (`d_basesNP`), 104 bytes.
pub unsafe fn step_through_8007fda0_806b5600(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(0x8007_FDA0, (this + 0x5E0) as u32);
    let field_6f4 = read_u16(this + 0x6F4) as i16 as u32;
    if (field_6f4 as i32) > 0 {
        write_u16(this + 0x6F4, field_6f4.wrapping_sub(1) as u16);
    }
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B5670` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_80095480_806b5670(this: usize, arg4: u32) -> u32 {
    if arg4 == 2 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0x2F8) as usize;
        call1(method, this as u32);
    }
    let result_2 = call2(0x8009_5480, this as u32, arg4);
    result_2
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B56D0` (`d_basesNP`), 260 bytes.
pub unsafe fn step_through_80064af0_806b56d0(this: usize) -> u32 {
    // The original's frame of 0x60 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2FC) as usize;
    call1(method, this as u32);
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
    let field_dc = read_f32(this + 0xDC);
    let field_e0 = read_f32(this + 0xE0);
    let field_e4 = read_f32(this + 0xE4);
    let method_call = platform::guest_fn!(0x801C_0C60, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x20) as u32, field_dc, field_e0, field_e4);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x20) as u32, (this + 0x7C) as u32);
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
    let result_10 = call2(0x8016_A1A0, (this + 0x544) as u32, 0);
    result_10
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B5920` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_8007f950_806b5920(this: usize) -> u32 {
    call1(0x8007_F950, (this + 0x5E0) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x98) as usize;
    let result_2 = call1(method, this as u32);
    let result_3 = call1(0x8016_A5D0, result_2);
    let field_538 = read_u32(this + 0x538);
    if field_538 != result_3 {
        let object_544 = read_u32(this + 0x544) as usize;
        let method_2 = read_u32(object_544 + 0x10) as usize;
        call1(method_2, (this + 0x544) as u32);
        let object_584 = read_u32(this + 0x584) as usize;
        let method_3 = read_u32(object_584 + 0x10) as usize;
        call1(method_3, (this + 0x584) as u32);
    }
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B5BC0` (`d_basesNP`), 108 bytes.
pub unsafe fn step_through_8006a4b0_806b5bc0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_6f4 = read_u16(this + 0x6F4) as i16 as u32;
    let chosen: u32;
    if field_6f4 == 0 {
        let global = read_u32(0x8042_9D60);
        call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
        let result_2 = call4(0x8019_8C30, global, 0x539, stack as u32, 0);
        write_u16(this + 0x6F4, 8);
        chosen = result_2;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x806B5C30` (`d_basesNP`), 28 bytes.
pub unsafe fn call_8007f950_806b5c30(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_AA64usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    let result = call1(0x8007_F950, (this + 0x5E0) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B5C50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b5c50() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B5C60` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_80162590_806b5c60(this: usize) -> u32 {
    let result = call1(0x8016_2590, this as u32);
    if result != 0 {
        let field_390 = u32::from(read_u8(result.wrapping_add(0x390) as usize));
        if field_390 == 0 {
            let field_6cc = read_u32(this + 0x6CC);
            let field_348 = u32::from(read_u8(result.wrapping_add(0x348) as usize));
            write_u8(this + 0x348, field_348 as u8);
            let chosen: u32;
            if field_6cc != 0 {
                let object_60 = read_u32(this + 0x60) as usize;
                let method = read_u32(object_60 + 0xD4) as usize;
                let result_2 = call2(method, this as u32, platform::rel(0x8082_C47Cu32));
                chosen = result_2;
            } else {
                chosen = field_348;
            }
            return chosen;
        }
    }
    let result_3 = call2(platform::rel(0x806B_59A0usize), this as u32, 0);
    result_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B5DF0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b5df0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B6180` (`d_basesNP`), 76 bytes.
pub unsafe fn step_through_8007f950_806b6180(this: usize) -> u32 {
    call1(0x8007_F950, (this + 0x5E0) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x98) as usize;
    let result_2 = call1(method, this as u32);
    write_u32(this + 0x360, 1);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B61D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b61d0() {
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B61E0` (`d_basesNP`), 456 bytes.
pub unsafe fn step_through_8015f470_806b61e0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_AA68usize));
    let global_2 = read_f32(platform::rel(0x807C_AB0Cusize));
    let method_call = platform::guest_fn!(0x8015_F470, fn(u32, f32, f32) -> u32);
    method_call((this + 0x6C8) as u32, global, global_2);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2A4) as usize;
    let result_4 = call1(method, this as u32);
    let field_6d4 = read_u16(this + 0x6D4) as i16 as u32;
    write_u32(stack, 0x4330_0000);
    let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_AB00usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_AB00usize) + 4)));
    write_u32(stack + 4, ((result_4 as i16 as u32).wrapping_sub(field_6d4)) ^ 0x8000_0000);
    let global_4 = read_f32(platform::rel(0x807C_AA64usize));
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    let chosen: f32;
    if fsubs(local_8, global_3) > global_4 {
        let global_5 = read_f32(platform::rel(0x807C_AA68usize));
        chosen = global_5;
    } else {
        let global_6 = read_f32(platform::rel(0x807C_AB10usize));
        chosen = global_6;
    }
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0x2A4) as usize;
    let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32, f32) -> u32);
    let result_5 = method_call(this as u32, field_6d4, fsubs(local_8, global_3), global_3 as f32);
    let global_7 = read_f32(platform::rel(0x807C_AB14usize));
    write_u32(stack + 0xC, fctiwz((f64::from(global_7) * f64::from(chosen)) as f32));
    let local_14 = read_u32(stack + 0xC);
    call3(0x8015_F340, (this + 0x6D4) as u32, result_5 as i16 as u32, local_14 as i16 as u32);
    let field_360 = read_u32(this + 0x360);
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    let field_6d4_2 = read_u16(this + 0x6D4) as i16 as u32;
    write_u16(this + 0x104, field_104.wrapping_add(field_6d4_2) as u16);
    let chosen_2: u32;
    if field_360 == 1 {
        let result_7 = call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
        let chosen_3: u32;
        if result_7 != 0 {
            let object_60_3 = read_u32(this + 0x60) as usize;
            let method_3 = read_u32(object_60_3 + 0xD4) as usize;
            let result_8 = call2(method_3, this as u32, platform::rel(0x8082_C4FCu32));
            chosen_3 = result_8;
        } else {
            let result_9 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
            let chosen_4: u32;
            if result_9 != 0 {
                let field_ec = read_f32(this + 0xEC);
                let global_8 = read_f32(platform::rel(0x807C_AA64usize));
                let chosen_5: u32;
                if field_ec <= global_8 {
                    let method_call = platform::guest_fn!(platform::rel(0x806B_4F90usize), fn(u32, f32) -> u32);
                    method_call(this as u32, field_ec);
                    let field_ec_2 = read_f32(this + 0xEC);
                    let global_9 = read_f32(platform::rel(0x807C_AA64usize));
                    let chosen_6: f32;
                    if field_ec_2 > global_9 {
                        chosen_6 = field_ec_2;
                    } else {
                        chosen_6 = -field_ec_2;
                    }
                    let global_10 = read_f32(platform::rel(0x807C_AAC8usize));
                    let field_360_2 = read_u32(this + 0x360);
                    let global_11 = read_f32(platform::rel(0x807C_AA64usize));
                    write_f32(this + 0xE8, global_11);
                    write_f32(this + 0xEC, (f64::from(global_10) * f64::from(chosen_6)) as f32);
                    write_u32(this + 0x360, field_360_2.wrapping_add(1));
                    let object_60_4 = read_u32(this + 0x60) as usize;
                    let method_4 = read_u32(object_60_4 + 0xD4) as usize;
                    let method_call = platform::guest_fn!(method_4, fn(u32, u32, u32, f32) -> u32);
                    let result_11 = method_call(this as u32, platform::rel(0x8082_C4FCu32), field_360_2, (f64::from(global_10) * f64::from(chosen_6)) as f32);
                    chosen_5 = result_11;
                } else {
                    chosen_5 = result_9;
                }
                chosen_4 = chosen_5;
            } else {
                chosen_4 = result_9;
            }
            chosen_3 = chosen_4;
        }
        chosen_2 = chosen_3;
    } else {
        chosen_2 = field_6d4_2;
    }
    chosen_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B63B0` (`d_basesNP`), 176 bytes.
pub unsafe fn step_through_806b4ed0_806b63b0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_AB20usize));
    let global_2 = read_f32(platform::rel(0x807C_AB24usize));
    let field_348 = u32::from(read_u8(this + 0x348));
    write_f32(this + 0x114, global);
    write_u8(this + 0x348, (field_348 ^ 1) as u8);
    let field_7f8354e8 = read_f32((((field_348 ^ 1) << 2).wrapping_add(platform::rel(0x807C_AB18u32))) as usize);
    write_f32(this + 0xE8, field_7f8354e8);
    write_f32(this + 0xEC, global_2);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2A4) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, f32, f32) -> u32);
    let result = method_call(this as u32, platform::rel(0x807C_AB18u32), field_348 ^ 1, platform::rel(0x807C_AA60u32), field_7f8354e8, global);
    write_u16(this + 0x6D4, 0u32.wrapping_sub(result) as u16);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0x284) as usize;
    let method_call = platform::guest_fn!(method_2, fn(u32) -> f32);
    let result_2 = method_call(this as u32);
    write_f32(this + 0xDC, result_2);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_3 + 0x284) as usize;
    let method_call = platform::guest_fn!(method_3, fn(u32) -> f32);
    let result_3 = method_call(this as u32);
    write_f32(this + 0xE0, result_3);
    let result_4 = call2(platform::rel(0x806B_4ED0usize), this as u32, 0);
    result_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B6460` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b6460() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B6470` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_8006cde0_806b6470(this: usize) -> u32 {
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    let field_6d4 = read_u16(this + 0x6D4) as i16 as u32;
    write_u32(this + 0x274, 0);
    write_u16(this + 0x104, field_104.wrapping_add(field_6d4) as u16);
    let result_3 = call4(0x8006_4F50, this as u32, 0, field_6d4, field_104);
    result_3
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B64D0` (`d_basesNP`), 104 bytes.
pub unsafe fn step_through_8016c890_806b64d0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_AB28usize));
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack, field_ac);
    write_f32(stack + 4, field_b0);
    write_f32(stack + 8, global);
    let method_call = platform::guest_fn!(0x8016_C890, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call(platform::rel(0x807F_5870u32), 0, stack as u32, 0, 0, field_ac, field_b0);
    let result_2 = call1(0x8016_2510, this as u32);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B6540` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b6540() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B6550` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b6550() {
}

/// Runs 18 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B6560` (`d_basesNP`), 1216 bytes.
pub unsafe fn step_through_80600160_806b6560() -> u32 {
    // The original's frame of 0xe0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 54]);
    let stack = locals.as_mut_ptr() as usize;
    write_u32(platform::rel(0x8082_C320usize), 0x8035_0068);
    write_u32(platform::rel(0x8082_C31Cusize), platform::rel(0x8082_C320u32));
    write_u32(platform::rel(0x8082_C318usize), 0);
    write_u32(platform::rel(0x8082_C324usize), platform::rel(0x8082_C314u32));
    write_u32(platform::rel(0x8082_C328usize), 0);
    write_u32(platform::rel(0x8082_C32Cusize), 0);
    write_u32(platform::rel(0x8082_C314usize), platform::rel(0x807E_A5B0u32));
    call5(platform::rel(0x8060_0160usize), platform::rel(0x8082_C314u32), platform::rel(0x8067_2B20u32), platform::rel(0x8082_C308u32), platform::rel(0x807E_A5B0u32), 0);
    call5(0x802D_C9A0, platform::rel(0x8082_C340u32), platform::rel(0x8067_2B90u32), platform::rel(0x8067_2BE0u32), 0x28, 6);
    call3(platform::rel(0x8060_0160usize), 0, platform::rel(0x806B_6A20u32), platform::rel(0x8082_C330u32));
    let global = read_u32(platform::rel(0x807F_5BACusize));
    let global_2 = read_u32(platform::rel(0x807F_5BB0usize));
    let global_3 = read_u32(platform::rel(0x807F_5BB4usize));
    let global_4 = read_u32(platform::rel(0x807F_5BB8usize));
    let global_5 = read_u32(platform::rel(0x807F_5BBCusize));
    let global_6 = read_u32(platform::rel(0x807F_5BC0usize));
    let global_7 = read_u32(platform::rel(0x807F_5BC4usize));
    let global_8 = read_u32(platform::rel(0x807F_5BC8usize));
    let global_9 = read_u32(platform::rel(0x807F_5BCCusize));
    write_u32(stack + 0x90, global);
    write_u32(stack + 0x94, global_2);
    write_u32(stack + 0x98, global_3);
    write_u32(stack + 0x9C, global_4);
    write_u32(stack + 0xA0, global_5);
    write_u32(stack + 0xA4, global_6);
    write_u32(stack + 0xA8, global_7);
    write_u32(stack + 0xAC, global_8);
    write_u32(stack + 0xB0, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x806B_4D70usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x807F_5BC4u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x8082_C43Cu32), platform::rel(0x807F_5C60u32));
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x8082_C448usize), local_b0);
    write_u32(platform::rel(0x8082_C44Cusize), local_b4);
    write_u32(platform::rel(0x8082_C450usize), local_b8);
    write_u32(platform::rel(0x8082_C454usize), local_a4);
    write_u32(platform::rel(0x8082_C458usize), local_a8);
    write_u32(platform::rel(0x8082_C45Cusize), local_ac);
    write_u32(platform::rel(0x8082_C460usize), local_98);
    write_u32(platform::rel(0x8082_C464usize), local_9c);
    write_u32(platform::rel(0x8082_C468usize), local_a0);
    write_u32(platform::rel(0x8082_C43Cusize), platform::rel(0x807F_5D08u32));
    write_u32(platform::rel(0x8082_C46Cusize), result_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_C43Cu32), platform::rel(0x806B_6AA0u32), platform::rel(0x8082_C430u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_10 = read_u32(platform::rel(0x807F_5BD0usize));
    let global_11 = read_u32(platform::rel(0x807F_5BD4usize));
    let global_12 = read_u32(platform::rel(0x807F_5BD8usize));
    let global_13 = read_u32(platform::rel(0x807F_5BDCusize));
    let global_14 = read_u32(platform::rel(0x807F_5BE0usize));
    let global_15 = read_u32(platform::rel(0x807F_5BE4usize));
    let global_16 = read_u32(platform::rel(0x807F_5BE8usize));
    let global_17 = read_u32(platform::rel(0x807F_5BECusize));
    let global_18 = read_u32(platform::rel(0x807F_5BF0usize));
    write_u32(stack + 0x6C, global_10);
    write_u32(stack + 0x70, global_11);
    write_u32(stack + 0x74, global_12);
    write_u32(stack + 0x78, global_13);
    write_u32(stack + 0x7C, global_14);
    write_u32(stack + 0x80, global_15);
    write_u32(stack + 0x84, global_16);
    write_u32(stack + 0x88, global_17);
    write_u32(stack + 0x8C, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x806B_4D80usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_7 = method_call(platform::rel(0x807F_5BE8u32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x8082_C47Cu32), platform::rel(0x807F_5C80u32));
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_C488usize), local_8c);
    write_u32(platform::rel(0x8082_C48Cusize), local_90);
    write_u32(platform::rel(0x8082_C490usize), local_94);
    write_u32(platform::rel(0x8082_C494usize), local_80);
    write_u32(platform::rel(0x8082_C498usize), local_84);
    write_u32(platform::rel(0x8082_C49Cusize), local_88);
    write_u32(platform::rel(0x8082_C4A0usize), local_74);
    write_u32(platform::rel(0x8082_C4A4usize), local_78);
    write_u32(platform::rel(0x8082_C4A8usize), local_7c);
    write_u32(platform::rel(0x8082_C47Cusize), platform::rel(0x807F_5D08u32));
    write_u32(platform::rel(0x8082_C4ACusize), result_7);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_C47Cu32), platform::rel(0x806B_6AA0u32), platform::rel(0x8082_C470u32), local_78, local_74, local_88, local_84, local_80);
    let global_19 = read_u32(platform::rel(0x807F_5BF4usize));
    let global_20 = read_u32(platform::rel(0x807F_5BF8usize));
    let global_21 = read_u32(platform::rel(0x807F_5BFCusize));
    let global_22 = read_u32(platform::rel(0x807F_5C00usize));
    let global_23 = read_u32(platform::rel(0x807F_5C04usize));
    let global_24 = read_u32(platform::rel(0x807F_5C08usize));
    let global_25 = read_u32(platform::rel(0x807F_5C0Cusize));
    let global_26 = read_u32(platform::rel(0x807F_5C10usize));
    let global_27 = read_u32(platform::rel(0x807F_5C14usize));
    write_u32(stack + 0x48, global_19);
    write_u32(stack + 0x4C, global_20);
    write_u32(stack + 0x50, global_21);
    write_u32(stack + 0x54, global_22);
    write_u32(stack + 0x58, global_23);
    write_u32(stack + 0x5C, global_24);
    write_u32(stack + 0x60, global_25);
    write_u32(stack + 0x64, global_26);
    write_u32(stack + 0x68, global_27);
    let method_call = platform::guest_fn!(platform::rel(0x806B_4D90usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_10 = method_call(platform::rel(0x807F_5C0Cu32), global_26, global_25, global_24, global_23, global_22, global_21, global_20);
    call2(0x8015_F7C0, platform::rel(0x8082_C4BCu32), platform::rel(0x807F_5CA0u32));
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_C4C8usize), local_68);
    write_u32(platform::rel(0x8082_C4CCusize), local_6c);
    write_u32(platform::rel(0x8082_C4D0usize), local_70);
    write_u32(platform::rel(0x8082_C4D4usize), local_5c);
    write_u32(platform::rel(0x8082_C4D8usize), local_60);
    write_u32(platform::rel(0x8082_C4DCusize), local_64);
    write_u32(platform::rel(0x8082_C4E0usize), local_50);
    write_u32(platform::rel(0x8082_C4E4usize), local_54);
    write_u32(platform::rel(0x8082_C4E8usize), local_58);
    write_u32(platform::rel(0x8082_C4BCusize), platform::rel(0x807F_5D08u32));
    write_u32(platform::rel(0x8082_C4ECusize), result_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_C4BCu32), platform::rel(0x806B_6AA0u32), platform::rel(0x8082_C4B0u32), local_54, local_50, local_64, local_60, local_5c);
    let global_28 = read_u32(platform::rel(0x807F_5C18usize));
    let global_29 = read_u32(platform::rel(0x807F_5C1Cusize));
    let global_30 = read_u32(platform::rel(0x807F_5C20usize));
    let global_31 = read_u32(platform::rel(0x807F_5C24usize));
    let global_32 = read_u32(platform::rel(0x807F_5C28usize));
    let global_33 = read_u32(platform::rel(0x807F_5C2Cusize));
    let global_34 = read_u32(platform::rel(0x807F_5C30usize));
    let global_35 = read_u32(platform::rel(0x807F_5C34usize));
    let global_36 = read_u32(platform::rel(0x807F_5C38usize));
    write_u32(stack + 0x24, global_28);
    write_u32(stack + 0x28, global_29);
    write_u32(stack + 0x2C, global_30);
    write_u32(stack + 0x30, global_31);
    write_u32(stack + 0x34, global_32);
    write_u32(stack + 0x38, global_33);
    write_u32(stack + 0x3C, global_34);
    write_u32(stack + 0x40, global_35);
    write_u32(stack + 0x44, global_36);
    let method_call = platform::guest_fn!(platform::rel(0x806B_4DA0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_13 = method_call(platform::rel(0x807F_5C30u32), global_35, global_34, global_33, global_32, global_31, global_30, global_29);
    call2(0x8015_F7C0, platform::rel(0x8082_C4FCu32), platform::rel(0x807F_5CC8u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_C508usize), local_44);
    write_u32(platform::rel(0x8082_C50Cusize), local_48);
    write_u32(platform::rel(0x8082_C510usize), local_4c);
    write_u32(platform::rel(0x8082_C514usize), local_38);
    write_u32(platform::rel(0x8082_C518usize), local_3c);
    write_u32(platform::rel(0x8082_C51Cusize), local_40);
    write_u32(platform::rel(0x8082_C520usize), local_2c);
    write_u32(platform::rel(0x8082_C524usize), local_30);
    write_u32(platform::rel(0x8082_C528usize), local_34);
    write_u32(platform::rel(0x8082_C4FCusize), platform::rel(0x807F_5D08u32));
    write_u32(platform::rel(0x8082_C52Cusize), result_13);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_C4FCu32), platform::rel(0x806B_6AA0u32), platform::rel(0x8082_C4F0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_37 = read_u32(platform::rel(0x807F_5C3Cusize));
    let global_38 = read_u32(platform::rel(0x807F_5C40usize));
    let global_39 = read_u32(platform::rel(0x807F_5C44usize));
    let global_40 = read_u32(platform::rel(0x807F_5C48usize));
    let global_41 = read_u32(platform::rel(0x807F_5C4Cusize));
    let global_42 = read_u32(platform::rel(0x807F_5C50usize));
    let global_43 = read_u32(platform::rel(0x807F_5C54usize));
    let global_44 = read_u32(platform::rel(0x807F_5C58usize));
    let global_45 = read_u32(platform::rel(0x807F_5C5Cusize));
    write_u32(stack, global_37);
    write_u32(stack + 4, global_38);
    write_u32(stack + 8, global_39);
    write_u32(stack + 0xC, global_40);
    write_u32(stack + 0x10, global_41);
    write_u32(stack + 0x14, global_42);
    write_u32(stack + 0x18, global_43);
    write_u32(stack + 0x1C, global_44);
    write_u32(stack + 0x20, global_45);
    let method_call = platform::guest_fn!(platform::rel(0x806B_4DB0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_16 = method_call(platform::rel(0x807F_5C54u32), global_44, global_43, global_42, global_41, global_40, global_39, global_38);
    call2(0x8015_F7C0, platform::rel(0x8082_C53Cu32), platform::rel(0x807F_5CE8u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_C548usize), local_20);
    write_u32(platform::rel(0x8082_C54Cusize), local_24);
    write_u32(platform::rel(0x8082_C550usize), local_28);
    write_u32(platform::rel(0x8082_C554usize), local_14);
    write_u32(platform::rel(0x8082_C558usize), local_18);
    write_u32(platform::rel(0x8082_C55Cusize), local_1c);
    write_u32(platform::rel(0x8082_C560usize), local_8);
    write_u32(platform::rel(0x8082_C564usize), local_c);
    write_u32(platform::rel(0x8082_C568usize), local_10);
    write_u32(platform::rel(0x8082_C53Cusize), platform::rel(0x807F_5D08u32));
    write_u32(platform::rel(0x8082_C56Cusize), result_16);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_18 = method_call(platform::rel(0x8082_C53Cu32), platform::rel(0x806B_6AA0u32), platform::rel(0x8082_C530u32), local_c, local_8, local_1c, local_18, local_14);
    result_18
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x806B6A20` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_806b6a20() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8082_C340u32), platform::rel(0x8067_2BE0u32), 0x28, 6);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806B6A40` (`d_basesNP`), 88 bytes.
pub unsafe fn destroy_806b6a40(arg3: u32, arg4: u32) {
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
/// - Address: `0x806B6B00` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_806b6be0_806b6b00(this: usize) -> u32 {
    let object_30 = read_u32(this + 0x30) as usize;
    let vtable = read_u32(object_30) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, object_30 as u32);
    let chosen: u32;
    if result == 0 {
        let object_30_2 = read_u32(this + 0x30) as usize;
        let object_30_3 = read_u32(object_30_2 + 0x30) as usize;
        let vtable_2 = read_u32(object_30_3) as usize;
        let method_2 = read_u32(vtable_2 + 0xC) as usize;
        let result_2 = call1(method_2, object_30_3 as u32);
        let chosen_2: u32;
        if result_2 == 0 {
            let object_30_4 = read_u32(object_30_2 + 0x30) as usize;
            let object_30_5 = read_u32(object_30_4 + 0x30) as usize;
            let vtable_3 = read_u32(object_30_5) as usize;
            let method_3 = read_u32(vtable_3 + 0xC) as usize;
            let result_3 = call1(method_3, object_30_5 as u32);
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
                    let method_5 = read_u32(vtable_5 + 0xC) as usize;
                    let result_5 = call1(method_5, object_30_9 as u32);
                    let chosen_5: u32;
                    if result_5 != 0 {
                        chosen_5 = object_30_8 as u32;
                    } else {
                        let field_30 = read_u32(object_30_8 + 0x30);
                        let result_6 = call1(platform::rel(0x806B_6BE0usize), field_30);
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
/// - Address: `0x806B6D50` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806b6d50(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B7250` (`d_basesNP`), 104 bytes.
pub unsafe fn step_through_806b7340_806b7250(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x806B_7340usize), this as u32);
    call1(platform::rel(0x806B_7890usize), this as u32);
    call2(0x8006_4F50, this as u32, 0);
    let field_1044 = read_u32(this + 0x1044);
    write_u32(this + 0x1044, field_1044.wrapping_add(1));
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B75D0` (`d_basesNP`), 180 bytes.
pub unsafe fn step_through_8006a4b0_806b75d0(this: usize, arg4: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_4 = read_u32(arg4 + 4) as usize;
    let field_4 = read_u32(this + 4);
    let field_38c = u32::from(read_u8(object_4 + 0x38C));
    let chosen: u32;
    if field_38c.wrapping_add(0xFF) & 0xFF <= 1 {
        let field_a1 = u32::from(read_u8(this + 0xA1));
        write_u8(this + 0xA1, (field_a1 | 2) as u8);
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method = read_u32(object_60 + 0x3F4) as usize;
        let result = call5(method, object_4 as u32, field_4, 0, object_4 as u32, field_38c);
        chosen = result;
    } else {
        let chosen_2: u32;
        if field_38c != 3 {
            let field_2d = u32::from(read_u8(arg4 + 0x2D));
            let chosen_3: u32;
            if field_2d == 2 {
                let field_8 = u32::from(read_u16(object_4 + 8));
                let chosen_4: u32;
                if field_8 == 0x68 {
                    let global = read_u32(0x8042_9D60);
                    call5(0x8006_A4B0, stack as u32, field_4.wrapping_add(0xAC), field_4, object_4 as u32, field_38c);
                    let result_3 = call4(0x8019_8C30, global, 0x269, stack as u32, 0);
                    chosen_4 = result_3;
                } else {
                    chosen_4 = this as u32;
                }
                chosen_3 = chosen_4;
            } else {
                chosen_3 = this as u32;
            }
            chosen_2 = chosen_3;
        } else {
            chosen_2 = this as u32;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x806B7A40` (`d_basesNP`), 24 bytes.
pub unsafe fn copy_into_e8_806b7a40(this: usize) {
    let global = read_f32(platform::rel(0x807C_AB48usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B7AC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b7ac0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B7B50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b7b50() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B7B60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b7b60() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B8960` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b8960() {
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B8970` (`d_basesNP`), 252 bytes.
pub unsafe fn step_through_802dca98_806b8970(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x14DC), platform::rel(0x8065_7200u32), 0x128, 2);
        call4(0x802D_CA98, arg3.wrapping_add(0x14AC), platform::rel(0x8060_1CD0u32), 0xC, 4);
        call4(0x802D_CA98, arg3.wrapping_add(0x104C), platform::rel(0x8064_1E50u32), 0x114, 4);
        call4(0x802D_CA98, arg3.wrapping_add(0xCD4), 0x8008_C260, 0xA4, 5);
        call4(0x802D_CA98, arg3.wrapping_add(0x540), platform::rel(0x8060_1CD0u32), 0xC, 0x78);
        call4(0x802D_CA98, arg3.wrapping_add(0x3F0), 0x8016_9D20, 0x40, 5);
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
/// - Address: `0x806B8A70` (`d_basesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_806b8a70() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_6018usize));
    let global_2 = read_u32(platform::rel(0x807F_601Cusize));
    let global_3 = read_u32(platform::rel(0x807F_6020usize));
    let global_4 = read_u32(platform::rel(0x807F_6024usize));
    let global_5 = read_u32(platform::rel(0x807F_6028usize));
    let global_6 = read_u32(platform::rel(0x807F_602Cusize));
    let global_7 = read_u32(platform::rel(0x807F_6030usize));
    let global_8 = read_u32(platform::rel(0x807F_6034usize));
    let global_9 = read_u32(platform::rel(0x807F_6038usize));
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
    method_call(platform::rel(0x8082_C580u32), platform::rel(0x807F_6084u32), platform::rel(0x807F_6030u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_C580usize), platform::rel(0x807F_60E8u32));
    write_u32(platform::rel(0x8082_C58Cusize), local_68);
    write_u32(platform::rel(0x8082_C590usize), local_6c);
    write_u32(platform::rel(0x8082_C594usize), local_70);
    write_u32(platform::rel(0x8082_C598usize), local_5c);
    write_u32(platform::rel(0x8082_C59Cusize), local_60);
    write_u32(platform::rel(0x8082_C5A0usize), local_64);
    write_u32(platform::rel(0x8082_C5A4usize), local_50);
    write_u32(platform::rel(0x8082_C5A8usize), local_54);
    write_u32(platform::rel(0x8082_C5ACusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_C580u32), platform::rel(0x806B_8CF0u32), platform::rel(0x8082_C570u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x807F_603Cusize));
    let global_11 = read_u32(platform::rel(0x807F_6040usize));
    let global_12 = read_u32(platform::rel(0x807F_6044usize));
    let global_13 = read_u32(platform::rel(0x807F_6048usize));
    let global_14 = read_u32(platform::rel(0x807F_604Cusize));
    let global_15 = read_u32(platform::rel(0x807F_6050usize));
    let global_16 = read_u32(platform::rel(0x807F_6054usize));
    let global_17 = read_u32(platform::rel(0x807F_6058usize));
    let global_18 = read_u32(platform::rel(0x807F_605Cusize));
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
    method_call(platform::rel(0x8082_C5C0u32), platform::rel(0x807F_60A4u32), platform::rel(0x807F_6054u32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_C5C0usize), platform::rel(0x807F_60E8u32));
    write_u32(platform::rel(0x8082_C5CCusize), local_44);
    write_u32(platform::rel(0x8082_C5D0usize), local_48);
    write_u32(platform::rel(0x8082_C5D4usize), local_4c);
    write_u32(platform::rel(0x8082_C5D8usize), local_38);
    write_u32(platform::rel(0x8082_C5DCusize), local_3c);
    write_u32(platform::rel(0x8082_C5E0usize), local_40);
    write_u32(platform::rel(0x8082_C5E4usize), local_2c);
    write_u32(platform::rel(0x8082_C5E8usize), local_30);
    write_u32(platform::rel(0x8082_C5ECusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_C5C0u32), platform::rel(0x806B_8CF0u32), platform::rel(0x8082_C5B0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x807F_6060usize));
    let global_20 = read_u32(platform::rel(0x807F_6064usize));
    let global_21 = read_u32(platform::rel(0x807F_6068usize));
    let global_22 = read_u32(platform::rel(0x807F_606Cusize));
    let global_23 = read_u32(platform::rel(0x807F_6070usize));
    let global_24 = read_u32(platform::rel(0x807F_6074usize));
    let global_25 = read_u32(platform::rel(0x807F_6078usize));
    let global_26 = read_u32(platform::rel(0x807F_607Cusize));
    let global_27 = read_u32(platform::rel(0x807F_6080usize));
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
    method_call(platform::rel(0x8082_C600u32), platform::rel(0x807F_60C8u32), platform::rel(0x807F_6078u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_C600usize), platform::rel(0x807F_60E8u32));
    write_u32(platform::rel(0x8082_C60Cusize), local_20);
    write_u32(platform::rel(0x8082_C610usize), local_24);
    write_u32(platform::rel(0x8082_C614usize), local_28);
    write_u32(platform::rel(0x8082_C618usize), local_14);
    write_u32(platform::rel(0x8082_C61Cusize), local_18);
    write_u32(platform::rel(0x8082_C620usize), local_1c);
    write_u32(platform::rel(0x8082_C624usize), global_19);
    write_u32(platform::rel(0x8082_C628usize), local_c);
    write_u32(platform::rel(0x8082_C62Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8082_C600u32), platform::rel(0x806B_8CF0u32), platform::rel(0x8082_C5F0u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B8D50` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806b8d50(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806B8DE0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806b8de0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B8F70` (`d_basesNP`), 204 bytes.
pub unsafe fn step_through_806b9040_806b8f70(this: usize) -> u32 {
    write_u32(this + 0x474, 0);
    call1(platform::rel(0x806B_9040usize), this as u32);
    let global = read_f32(platform::rel(0x807C_AC30usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, platform::rel(0x807C_AC18u32), platform::rel(0x807C_AC0Cu32), platform::rel(0x807C_AC24u32));
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x807C_ABE8u32));
    let field_120 = read_u32(this + 0x120);
    let global_2 = read_f32(platform::rel(0x807C_AC34usize));
    let global_3 = read_f32(platform::rel(0x807C_AC38usize));
    let global_4 = read_f32(platform::rel(0x807C_AC3Cusize));
    write_u32(this + 0x120, field_120 | 0x80);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, global_2);
    write_f32(this + 0x318, global_3);
    write_f32(this + 0x31C, global_3);
    write_f32(this + 0x328, global_4);
    write_f32(this + 0x32C, global_4);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32) -> u32);
    method_call((this + 0x394) as u32, platform::rel(0x8082_C640u32), global_3, global_2);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B91F0` (`d_basesNP`), 124 bytes.
pub unsafe fn step_through_80064540_806b91f0(this: usize) -> u32 {
    let result = call1(0x8006_4540, this as u32);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x28) as usize;
        let result_2 = call1(method, (this + 0x394) as u32);
        let vtable = read_u32(result_2 as usize) as usize;
        let method_2 = read_u32(vtable + 0x14) as usize;
        let result_3 = call2(method_2, result_2, platform::rel(0x8082_C640u32));
        chosen = (((0u32.wrapping_sub(result_3) | result_3) >> 31).leading_zeros()) >> 5;
    }
    chosen
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x806B9270` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_806b9270(this: usize) -> u32 {
    let object_3f0 = read_u32(this + 0x3F0) as usize;
    let method = read_u32(object_3f0 + 0x14) as usize;
    call1(method, (this + 0x3F0) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B92A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b92a0() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806B92B0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806b92b0() -> u32 {
    1
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x806B9890` (`d_basesNP`), 24 bytes.
pub unsafe fn copy_into_e8_806b9890(this: usize) {
    let global = read_f32(platform::rel(0x807C_AC34usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B98B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b98b0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B9A20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b9a20() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B9C10` (`d_basesNP`), 80 bytes.
pub unsafe fn step_through_8006a4b0_806b9c10(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_9D60);
    call3(0x8006_A4B0, stack as u32, arg3.wrapping_add(0xAC), arg3);
    let result_2 = call4(0x8019_8C30, global, 0x51E, stack as u32, 0);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B9D00` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b9d00() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B9D10` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b9d10() {
}

/// Calls `0x80162510`.
///
/// # Original (untabled)
/// - Address: `0x806B9D20` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_80162510_806b9d20(arg3: u32) -> u32 {
    let result = call1(0x8016_2510, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B9D30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b9d30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B9D40` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b9d40() {
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B9D50` (`d_basesNP`), 232 bytes.
pub unsafe fn step_through_8016d4b0_806b9d50(this: usize, arg4: u32) {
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
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B9E40` (`d_basesNP`), 824 bytes.
pub unsafe fn step_through_8015f7c0_806b9e40() -> u32 {
    // The original's frame of 0xb0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 42]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_62D8usize));
    let global_2 = read_u32(platform::rel(0x807F_62DCusize));
    let global_3 = read_u32(platform::rel(0x807F_62E0usize));
    let global_4 = read_u32(platform::rel(0x807F_62E4usize));
    let global_5 = read_u32(platform::rel(0x807F_62E8usize));
    let global_6 = read_u32(platform::rel(0x807F_62ECusize));
    let global_7 = read_u32(platform::rel(0x807F_62F0usize));
    let global_8 = read_u32(platform::rel(0x807F_62F4usize));
    let global_9 = read_u32(platform::rel(0x807F_62F8usize));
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
    method_call(platform::rel(0x8082_C640u32), platform::rel(0x807F_6368u32), platform::rel(0x807F_62F0u32), global_8, global_7, global_6, global_5, global_4);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_C640usize), platform::rel(0x807F_63FCu32));
    write_u32(platform::rel(0x8082_C64Cusize), local_8c);
    write_u32(platform::rel(0x8082_C650usize), local_90);
    write_u32(platform::rel(0x8082_C654usize), local_94);
    write_u32(platform::rel(0x8082_C658usize), local_80);
    write_u32(platform::rel(0x8082_C65Cusize), local_84);
    write_u32(platform::rel(0x8082_C660usize), local_88);
    write_u32(platform::rel(0x8082_C664usize), local_74);
    write_u32(platform::rel(0x8082_C668usize), local_78);
    write_u32(platform::rel(0x8082_C66Cusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_C640u32), platform::rel(0x806B_A180u32), platform::rel(0x8082_C630u32), local_78, local_74, local_88, local_84, local_80);
    let global_10 = read_u32(platform::rel(0x807F_62FCusize));
    let global_11 = read_u32(platform::rel(0x807F_6300usize));
    let global_12 = read_u32(platform::rel(0x807F_6304usize));
    let global_13 = read_u32(platform::rel(0x807F_6308usize));
    let global_14 = read_u32(platform::rel(0x807F_630Cusize));
    let global_15 = read_u32(platform::rel(0x807F_6310usize));
    let global_16 = read_u32(platform::rel(0x807F_6314usize));
    let global_17 = read_u32(platform::rel(0x807F_6318usize));
    let global_18 = read_u32(platform::rel(0x807F_631Cusize));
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
    method_call(platform::rel(0x8082_C680u32), platform::rel(0x807F_638Cu32), platform::rel(0x807F_6314u32), global_17, global_16, global_15, global_14, global_13);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_C680usize), platform::rel(0x807F_63FCu32));
    write_u32(platform::rel(0x8082_C68Cusize), local_68);
    write_u32(platform::rel(0x8082_C690usize), local_6c);
    write_u32(platform::rel(0x8082_C694usize), local_70);
    write_u32(platform::rel(0x8082_C698usize), local_5c);
    write_u32(platform::rel(0x8082_C69Cusize), local_60);
    write_u32(platform::rel(0x8082_C6A0usize), local_64);
    write_u32(platform::rel(0x8082_C6A4usize), local_50);
    write_u32(platform::rel(0x8082_C6A8usize), local_54);
    write_u32(platform::rel(0x8082_C6ACusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_C680u32), platform::rel(0x806B_A180u32), platform::rel(0x8082_C670u32), local_54, local_50, local_64, local_60, local_5c);
    let global_19 = read_u32(platform::rel(0x807F_6320usize));
    let global_20 = read_u32(platform::rel(0x807F_6324usize));
    let global_21 = read_u32(platform::rel(0x807F_6328usize));
    let global_22 = read_u32(platform::rel(0x807F_632Cusize));
    let global_23 = read_u32(platform::rel(0x807F_6330usize));
    let global_24 = read_u32(platform::rel(0x807F_6334usize));
    let global_25 = read_u32(platform::rel(0x807F_6338usize));
    let global_26 = read_u32(platform::rel(0x807F_633Cusize));
    let global_27 = read_u32(platform::rel(0x807F_6340usize));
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
    method_call(platform::rel(0x8082_C6C0u32), platform::rel(0x807F_63B0u32), platform::rel(0x807F_6338u32), global_26, global_25, global_24, global_23, global_22);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_C6C0usize), platform::rel(0x807F_63FCu32));
    write_u32(platform::rel(0x8082_C6CCusize), local_44);
    write_u32(platform::rel(0x8082_C6D0usize), local_48);
    write_u32(platform::rel(0x8082_C6D4usize), local_4c);
    write_u32(platform::rel(0x8082_C6D8usize), local_38);
    write_u32(platform::rel(0x8082_C6DCusize), local_3c);
    write_u32(platform::rel(0x8082_C6E0usize), local_40);
    write_u32(platform::rel(0x8082_C6E4usize), local_2c);
    write_u32(platform::rel(0x8082_C6E8usize), local_30);
    write_u32(platform::rel(0x8082_C6ECusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_C6C0u32), platform::rel(0x806B_A180u32), platform::rel(0x8082_C6B0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_28 = read_u32(platform::rel(0x807F_6344usize));
    let global_29 = read_u32(platform::rel(0x807F_6348usize));
    let global_30 = read_u32(platform::rel(0x807F_634Cusize));
    let global_31 = read_u32(platform::rel(0x807F_6350usize));
    let global_32 = read_u32(platform::rel(0x807F_6354usize));
    let global_33 = read_u32(platform::rel(0x807F_6358usize));
    let global_34 = read_u32(platform::rel(0x807F_635Cusize));
    let global_35 = read_u32(platform::rel(0x807F_6360usize));
    let global_36 = read_u32(platform::rel(0x807F_6364usize));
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
    method_call(platform::rel(0x8082_C700u32), platform::rel(0x807F_63D4u32), platform::rel(0x807F_635Cu32), global_35, global_34, global_33, global_32, global_31);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_C700usize), platform::rel(0x807F_63FCu32));
    write_u32(platform::rel(0x8082_C70Cusize), local_20);
    write_u32(platform::rel(0x8082_C710usize), local_24);
    write_u32(platform::rel(0x8082_C714usize), local_28);
    write_u32(platform::rel(0x8082_C718usize), local_14);
    write_u32(platform::rel(0x8082_C71Cusize), local_18);
    write_u32(platform::rel(0x8082_C720usize), local_1c);
    write_u32(platform::rel(0x8082_C724usize), global_28);
    write_u32(platform::rel(0x8082_C728usize), local_c);
    write_u32(platform::rel(0x8082_C72Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_8 = method_call(platform::rel(0x8082_C700u32), platform::rel(0x806B_A180u32), platform::rel(0x8082_C6F0u32), local_c, global_28, local_1c, local_18, local_14);
    result_8
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806BA1E0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806ba1e0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806BA270` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806ba270(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806BA360` (`d_basesNP`), 120 bytes.
pub unsafe fn step_through_8008c3e0_806ba360(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u8(this + 0x348, ((field_4 >> 4) & 1) as u8);
    write_u32(this + 0x3D4, field_4 & 3);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x807C_AC68u32));
    call1(0x8008_C330, (this + 0x148) as u32);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call2(method, (this + 0x394) as u32, platform::rel(0x8082_C740u32));
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806BA3E0` (`d_basesNP`), 76 bytes.
pub unsafe fn step_through_80064f50_806ba3e0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806BA430` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806ba430() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806BA440` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806ba440() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806BA450` (`d_basesNP`), 224 bytes.
pub unsafe fn return_1_806ba450() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806BA650` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806ba650() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806BA6B0` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800671b0_806ba6b0(arg3: u32, arg4: u32) {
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
/// - Address: `0x806BA710` (`d_basesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_806ba710() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_6520usize));
    let global_2 = read_u32(platform::rel(0x807F_652Cusize));
    let global_3 = read_u32(platform::rel(0x807F_6524usize));
    let global_4 = read_u32(platform::rel(0x807F_6528usize));
    let global_5 = read_u32(platform::rel(0x807F_6530usize));
    let global_6 = read_u32(platform::rel(0x807F_6534usize));
    let global_7 = read_u32(platform::rel(0x807F_6538usize));
    let global_8 = read_u32(platform::rel(0x807F_653Cusize));
    let global_9 = read_u32(platform::rel(0x807F_6540usize));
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
    method_call(platform::rel(0x8082_C740u32), platform::rel(0x807F_6544u32), platform::rel(0x807F_6538u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_C740usize), platform::rel(0x807F_656Cu32));
    write_u32(platform::rel(0x8082_C74Cusize), local_20);
    write_u32(platform::rel(0x8082_C750usize), local_24);
    write_u32(platform::rel(0x8082_C754usize), local_28);
    write_u32(platform::rel(0x8082_C758usize), local_14);
    write_u32(platform::rel(0x8082_C75Cusize), local_18);
    write_u32(platform::rel(0x8082_C760usize), local_1c);
    write_u32(platform::rel(0x8082_C764usize), local_8);
    write_u32(platform::rel(0x8082_C768usize), local_c);
    write_u32(platform::rel(0x8082_C76Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x8082_C740u32), platform::rel(0x806B_A820u32), platform::rel(0x8082_C730u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806BA880` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806ba880(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806BA910` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806ba910(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806BAAD0` (`d_basesNP`), 240 bytes.
pub unsafe fn step_through_8008c3e0_806baad0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x130) as usize;
    call1(method, this as u32);
    let field_4 = read_u32(this + 4);
    let field_7f809978 = read_f32(((field_4.rotate_left(2) & 0x3C).wrapping_add(platform::rel(0x807F_6688u32))) as usize);
    write_f32(this + 0xDC, field_7f809978);
    write_f32(this + 0xE0, field_7f809978);
    write_f32(this + 0xE4, field_7f809978);
    call4(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x807F_65D0u32), (field_4.rotate_left(2) & 0x3C).wrapping_add(platform::rel(0x807F_6678u32)));
    call1(platform::rel(0x806B_AED0usize), this as u32);
    let global = read_f32(platform::rel(0x807F_66A0usize));
    let field_e0 = read_f32(this + 0xE0);
    let global_2 = read_f32(platform::rel(0x807F_669Cusize));
    let field_dc = read_f32(this + 0xDC);
    let global_3 = read_f32(platform::rel(0x807C_ACB0usize));
    write_f32(this + 0x320, global_3);
    write_f32(this + 0x324, global_3);
    write_f32(this + 0x318, (f64::from(global_2) * f64::from(field_dc)) as f32);
    write_f32(this + 0x31C, (f64::from(global) * f64::from(field_e0)) as f32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0x134) as usize;
    let method_call = platform::guest_fn!(method_2, fn(u32, f32, f32, f32) -> u32);
    method_call(this as u32, (f64::from(global_2) * f64::from(field_dc)) as f32, global_2, (f64::from(global) * f64::from(field_e0)) as f32);
    write_u32(this + 0x6E0, 0xFFFF_FFFF);
    write_u32(this + 0x710, 0xFFFF_FFFF);
    let object_394 = read_u32(this + 0x394) as usize;
    let method_3 = read_u32(object_394 + 0x18) as usize;
    call2(method_3, (this + 0x394) as u32, platform::rel(0x8082_C77Cu32));
    1
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806BAD60` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_80064af0_806bad60(this: usize) -> u32 {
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
    let local_1c = read_f32(stack + 0x14);
    let local_20 = read_f32(stack + 0x18);
    let local_24 = read_f32(stack + 0x1C);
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
    call2(0x8016_A170, (this + 0x3F0) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x3F0) as u32, (this + 0xDC) as u32);
    let result_8 = call2(0x8016_A1A0, (this + 0x3F0) as u32, 0);
    result_8
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x806BAE40` (`d_basesNP`), 68 bytes.
pub unsafe fn call_slot_14_806bae40(this: usize) -> u32 {
    let global = u32::from(read_u8(platform::rel(0x807F_66C0usize)));
    if global != 0 {
        let object_3f0 = read_u32(this + 0x3F0) as usize;
        let method = read_u32(object_3f0 + 0x14) as usize;
        call2(method, (this + 0x3F0) as u32, platform::rel(0x807F_6678u32));
    }
    1
}

/// Calls `0x806C1BB0`.
///
/// # Original (untabled)
/// - Address: `0x806BAE90` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_806c1bb0_806bae90(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x806C_1BB0usize), arg3);
    result
}

/// Calls `0x806C1BC0`.
///
/// # Original (untabled)
/// - Address: `0x806BAEA0` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_806c1bc0_806baea0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x806C_1BC0usize), arg3);
    result
}

/// Runs 16 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806BB080` (`d_basesNP`), 408 bytes.
pub unsafe fn step_through_8006a4b0_806bb080(this: usize, arg4: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let object_4 = read_u32(arg4 + 4) as usize;
    let object_4_2 = read_u32(this + 4) as usize;
    let field_38c = u32::from(read_u8(object_4 + 0x38C));
    let chosen: u32;
    if field_38c.wrapping_add(0xFF) & 0xFF <= 1 {
        let field_a1 = u32::from(read_u8(this + 0xA1));
        write_u8(this + 0xA1, (field_a1 | 2) as u8);
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method = read_u32(object_60 + 0x3D4) as usize;
        let result = call3(method, object_4 as u32, arg4 as u32, field_38c);
        if result == 0 {
            let object_60_2 = read_u32(object_4 + 0x60) as usize;
            let method_2 = read_u32(object_60_2 + 0x3F0) as usize;
            let result_2 = call1(method_2, object_4 as u32);
            if result_2 == 0 {
                let object_60_3 = read_u32(object_4 + 0x60) as usize;
                let method_3 = read_u32(object_60_3 + 0x3F4) as usize;
                call3(method_3, object_4 as u32, object_4_2 as u32, 0);
                let object_60_4 = read_u32(object_4 + 0x60) as usize;
                let method_4 = read_u32(object_60_4 + 0x3D4) as usize;
                let result_4 = call1(method_4, object_4 as u32);
                if result_4 == 0 {
                    let field_4 = read_u32(object_4_2 + 4);
                    if field_4 & 0xF != 0 {
                        return result_4;
                    }
                }
                let object_394 = read_u32(object_4_2 + 0x394) as usize;
                let method_5 = read_u32(object_394 + 0x18) as usize;
                let result_5 = call2(method_5, (object_4_2 + 0x394) as u32, platform::rel(0x8082_C83Cu32));
                return result_5;
            }
            let field_4_2 = read_u32(object_4_2 + 4);
            if field_4_2 & 0xF != 0 {
                let object_60_5 = read_u32(object_4 + 0x60) as usize;
                let method_6 = read_u32(object_60_5 + 0x3F4) as usize;
                call3(method_6, object_4 as u32, object_4_2 as u32, 0);
                let object_60_6 = read_u32(object_4 + 0x60) as usize;
                let method_7 = read_u32(object_60_6 + 0x3D4) as usize;
                let result_7 = call1(method_7, object_4 as u32);
                if result_7 == 0 {
                    let field_4_3 = read_u32(object_4_2 + 4);
                    if field_4_3 & 0xF != 0 {
                        return result_7;
                    }
                }
                let object_394_2 = read_u32(object_4_2 + 0x394) as usize;
                let method_8 = read_u32(object_394_2 + 0x18) as usize;
                let result_8 = call2(method_8, (object_4_2 + 0x394) as u32, platform::rel(0x8082_C83Cu32));
                return result_8;
            }
        }
        let field_4_4 = read_u32(object_4_2 + 4);
        if field_4_4 & 0xF == 0 {
            let global = read_u32(0x8042_9D60);
            call2(0x8006_A4B0, (stack + 8) as u32, (object_4_2 + 0xAC) as u32);
            call4(0x8019_8C30, global, 0x5CC, (stack + 8) as u32, 0);
        } else {
            if field_4_4 & 0xF == 1 {
                let global_2 = read_u32(0x8042_9D60);
                call2(0x8006_A4B0, stack as u32, (object_4_2 + 0xAC) as u32);
                call4(0x8019_8C30, global_2, 0x5CD, stack as u32, 0);
            }
        }
        let object_60_7 = read_u32(object_4 + 0x60) as usize;
        let method_9 = read_u32(object_60_7 + 0x3F4) as usize;
        call3(method_9, object_4 as u32, object_4_2 as u32, 0);
        let object_60_8 = read_u32(object_4 + 0x60) as usize;
        let method_10 = read_u32(object_60_8 + 0x3D4) as usize;
        let result_14 = call1(method_10, object_4 as u32);
        if result_14 == 0 {
            let field_4_5 = read_u32(object_4_2 + 4);
            if field_4_5 & 0xF != 0 {
                return result_14;
            }
        }
        let object_394_3 = read_u32(object_4_2 + 0x394) as usize;
        let method_11 = read_u32(object_394_3 + 0x18) as usize;
        let result_15 = call2(method_11, (object_4_2 + 0x394) as u32, platform::rel(0x8082_C83Cu32));
        chosen = result_15;
    } else {
        let field_2d = u32::from(read_u8(arg4 + 0x2D));
        let chosen_2: u32;
        if field_2d == 2 {
            let field_4_6 = read_u32(object_4_2 + 4);
            let chosen_3: u32;
            if field_4_6 & 0xF == 0 {
                let field_a1_2 = u32::from(read_u8(this + 0xA1));
                write_u8(this + 0xA1, (field_a1_2 | 2) as u8);
                let result_16 = call3(platform::rel(0x806C_2140usize), object_4_2 as u32, arg4 as u32, field_38c);
                chosen_3 = result_16;
            } else {
                chosen_3 = this as u32;
            }
            chosen_2 = chosen_3;
        } else {
            chosen_2 = this as u32;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806BB300` (`d_basesNP`), 244 bytes.
pub unsafe fn step_through_800e78e0_806bb300(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4 = read_u32(this + 4);
    let chosen: u32;
    if field_4 & 0xF == 0 {
        call4(0x800E_78E0, (stack + 0x24) as u32, (this + 0x3F0) as u32, platform::rel(0x807F_6620u32), 0x8037_7DC8);
        let field_e4 = read_f32(this + 0xE4);
        let field_e0 = read_f32(this + 0xE0);
        let field_dc = read_f32(this + 0xDC);
        write_f32(stack + 0x18, field_dc);
        write_f32(stack + 0x1C, field_e0);
        write_f32(stack + 0x20, field_e4);
        let method_call = platform::guest_fn!(0x8016_C890, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
        let result_2 = method_call(platform::rel(0x807F_6644u32), 0, (stack + 0x24) as u32, 0, (stack + 0x18) as u32, field_e0, field_dc);
        chosen = result_2;
    } else {
        let chosen_2: u32;
        if field_4 & 0xF == 1 {
            call4(0x800E_78E0, (stack + 0xC) as u32, (this + 0x3F0) as u32, platform::rel(0x807F_6620u32), 0x8037_7DC8);
            let field_e4_2 = read_f32(this + 0xE4);
            let global = read_f32(platform::rel(0x807C_ACC8usize));
            let field_e0_2 = read_f32(this + 0xE0);
            let field_dc_2 = read_f32(this + 0xDC);
            write_f32(stack + 8, (f64::from(field_e4_2) * f64::from(global)) as f32);
            write_f32(stack, (f64::from(field_dc_2) * f64::from(global)) as f32);
            write_f32(stack + 4, (f64::from(field_e0_2) * f64::from(global)) as f32);
            let method_call = platform::guest_fn!(0x8016_C890, fn(u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
            let result_4 = method_call(platform::rel(0x807F_6658u32), 0, (stack + 0xC) as u32, 0, stack as u32, (f64::from(field_e0_2) * f64::from(global)) as f32, global, (f64::from(field_e4_2) * f64::from(global)) as f32);
            chosen_2 = result_4;
        } else {
            chosen_2 = this as u32;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x806BB400` (`d_basesNP`), 24 bytes.
pub unsafe fn copy_into_e8_806bb400(this: usize) {
    let global = read_f32(platform::rel(0x807C_ACB0usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806BB420` (`d_basesNP`), 64 bytes.
pub unsafe fn step_through_806bb220_806bb420(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x134) as usize;
    call1(method, this as u32);
    let result_2 = call1(platform::rel(0x806B_B220usize), this as u32);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806BB460` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806bb460() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806BBB10` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806bbb10() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806BBB20` (`d_basesNP`), 112 bytes.
pub unsafe fn step_through_80162d00_806bbb20(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_6d8 = read_u32(this + 0x6D8);
    let result = call1(0x8016_2D00, field_6d8);
    let result_2 = call2(0x8006_CED0, stack as u32, result);
    let local_c = read_f32(stack + 4);
    let field_b0 = read_f32(this + 0xB0);
    let local_8 = read_f32(stack);
    let field_ac = read_f32(this + 0xAC);
    let method_call = platform::guest_fn!(0x8016_11C0, fn(u32, f32, f32, f32) -> u32);
    let result_3 = method_call(result_2, fsubs(f64::from(local_c), f64::from(field_b0)), fsubs(f64::from(local_8), f64::from(field_ac)), local_c);
    write_u16(this + 0x6DC, result_3 as u16);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xEC) as usize;
    let result_4 = call1(method, this as u32);
    result_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806BBCD0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806bbcd0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806BBCE0` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_8016c890_806bbce0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_ACD0usize));
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack + 0xC, field_ac);
    write_f32(stack + 0x10, field_b0);
    write_f32(stack + 0x14, global);
    let field_e4 = read_f32(this + 0xE4);
    let field_e0 = read_f32(this + 0xE0);
    let field_dc = read_f32(this + 0xDC);
    write_f32(stack, field_dc);
    write_f32(stack + 4, field_e0);
    write_f32(stack + 8, field_e4);
    let method_call = platform::guest_fn!(0x8016_C890, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call(platform::rel(0x807F_6668u32), 0, (stack + 0xC) as u32, 0, stack as u32, field_e0, field_dc);
    let result_2 = call1(0x8016_2510, this as u32);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806BBD60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806bbd60() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806BBD70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806bbd70() {
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806BBD80` (`d_basesNP`), 236 bytes.
pub unsafe fn step_through_8016d4b0_806bbd80(this: usize, arg4: u32) {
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

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806BBE70` (`d_basesNP`), 980 bytes.
pub unsafe fn step_through_806bc320_806bbe70() -> u32 {
    // The original's frame of 0xd0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 50]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_683Cusize));
    let global_2 = read_u32(platform::rel(0x807F_6840usize));
    let global_3 = read_u32(platform::rel(0x807F_6844usize));
    let global_4 = read_u32(platform::rel(0x807F_6848usize));
    let global_5 = read_u32(platform::rel(0x807F_684Cusize));
    let global_6 = read_u32(platform::rel(0x807F_6850usize));
    let global_7 = read_u32(platform::rel(0x807F_6854usize));
    let global_8 = read_u32(platform::rel(0x807F_6858usize));
    let global_9 = read_u32(platform::rel(0x807F_685Cusize));
    write_u32(stack + 0x84, global);
    write_u32(stack + 0x88, global_2);
    write_u32(stack + 0x8C, global_3);
    write_u32(stack + 0x90, global_4);
    write_u32(stack + 0x94, global_5);
    write_u32(stack + 0x98, global_6);
    write_u32(stack + 0x9C, global_7);
    write_u32(stack + 0xA0, global_8);
    write_u32(stack + 0xA4, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x806B_C320usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x807F_6854u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x8082_C77Cu32), platform::rel(0x807F_68CCu32));
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    write_u32(platform::rel(0x8082_C788usize), local_a4);
    write_u32(platform::rel(0x8082_C78Cusize), local_a8);
    write_u32(platform::rel(0x8082_C790usize), local_ac);
    write_u32(platform::rel(0x8082_C794usize), local_98);
    write_u32(platform::rel(0x8082_C798usize), local_9c);
    write_u32(platform::rel(0x8082_C79Cusize), local_a0);
    write_u32(platform::rel(0x8082_C7A0usize), local_8c);
    write_u32(platform::rel(0x8082_C7A4usize), local_90);
    write_u32(platform::rel(0x8082_C7A8usize), local_94);
    write_u32(platform::rel(0x8082_C77Cusize), platform::rel(0x807F_6940u32));
    write_u32(platform::rel(0x8082_C7ACusize), result);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_C77Cu32), platform::rel(0x806B_C2B0u32), platform::rel(0x8082_C770u32), local_90, local_8c, local_a0, local_9c, local_98);
    let global_10 = read_u32(platform::rel(0x807F_6860usize));
    let global_11 = read_u32(platform::rel(0x807F_6864usize));
    let global_12 = read_u32(platform::rel(0x807F_6868usize));
    let global_13 = read_u32(platform::rel(0x807F_686Cusize));
    let global_14 = read_u32(platform::rel(0x807F_6870usize));
    let global_15 = read_u32(platform::rel(0x807F_6874usize));
    let global_16 = read_u32(platform::rel(0x807F_6878usize));
    let global_17 = read_u32(platform::rel(0x807F_687Cusize));
    let global_18 = read_u32(platform::rel(0x807F_6880usize));
    write_u32(stack + 0x60, global_10);
    write_u32(stack + 0x64, global_11);
    write_u32(stack + 0x68, global_12);
    write_u32(stack + 0x6C, global_13);
    write_u32(stack + 0x70, global_14);
    write_u32(stack + 0x74, global_15);
    write_u32(stack + 0x78, global_16);
    write_u32(stack + 0x7C, global_17);
    write_u32(stack + 0x80, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x806B_C310usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x807F_6878u32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x8082_C7BCu32), platform::rel(0x807F_68E8u32));
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    write_u32(platform::rel(0x8082_C7C8usize), local_80);
    write_u32(platform::rel(0x8082_C7CCusize), local_84);
    write_u32(platform::rel(0x8082_C7D0usize), local_88);
    write_u32(platform::rel(0x8082_C7D4usize), local_74);
    write_u32(platform::rel(0x8082_C7D8usize), local_78);
    write_u32(platform::rel(0x8082_C7DCusize), local_7c);
    write_u32(platform::rel(0x8082_C7E0usize), local_68);
    write_u32(platform::rel(0x8082_C7E4usize), local_6c);
    write_u32(platform::rel(0x8082_C7E8usize), local_70);
    write_u32(platform::rel(0x8082_C7BCusize), platform::rel(0x807F_6940u32));
    write_u32(platform::rel(0x8082_C7ECusize), result_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_C7BCu32), platform::rel(0x806B_C2B0u32), platform::rel(0x8082_C7B0u32), local_6c, local_68, local_7c, local_78, local_74);
    let global_19 = read_u32(platform::rel(0x807F_6884usize));
    let global_20 = read_u32(platform::rel(0x807F_6888usize));
    let global_21 = read_u32(platform::rel(0x807F_688Cusize));
    let global_22 = read_u32(platform::rel(0x807F_6890usize));
    let global_23 = read_u32(platform::rel(0x807F_6894usize));
    let global_24 = read_u32(platform::rel(0x807F_6898usize));
    let global_25 = read_u32(platform::rel(0x807F_689Cusize));
    let global_26 = read_u32(platform::rel(0x807F_68A0usize));
    let global_27 = read_u32(platform::rel(0x807F_68A4usize));
    write_u32(stack + 0x3C, global_19);
    write_u32(stack + 0x40, global_20);
    write_u32(stack + 0x44, global_21);
    write_u32(stack + 0x48, global_22);
    write_u32(stack + 0x4C, global_23);
    write_u32(stack + 0x50, global_24);
    write_u32(stack + 0x54, global_25);
    write_u32(stack + 0x58, global_26);
    write_u32(stack + 0x5C, global_27);
    let method_call = platform::guest_fn!(platform::rel(0x806B_AAB0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_7 = method_call(platform::rel(0x807F_689Cu32), global_26, global_25, global_24, global_23, global_22, global_21, global_20);
    call2(0x8015_F7C0, platform::rel(0x8082_C7FCu32), platform::rel(0x807F_6904u32));
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    write_u32(platform::rel(0x8082_C808usize), local_5c);
    write_u32(platform::rel(0x8082_C80Cusize), local_60);
    write_u32(platform::rel(0x8082_C810usize), local_64);
    write_u32(platform::rel(0x8082_C814usize), local_50);
    write_u32(platform::rel(0x8082_C818usize), local_54);
    write_u32(platform::rel(0x8082_C81Cusize), local_58);
    write_u32(platform::rel(0x8082_C820usize), local_44);
    write_u32(platform::rel(0x8082_C824usize), local_48);
    write_u32(platform::rel(0x8082_C828usize), local_4c);
    write_u32(platform::rel(0x8082_C7FCusize), platform::rel(0x807F_6940u32));
    write_u32(platform::rel(0x8082_C82Cusize), result_7);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_C7FCu32), platform::rel(0x806B_C2B0u32), platform::rel(0x8082_C7F0u32), local_48, local_44, local_58, local_54, local_50);
    let global_28 = read_u32(platform::rel(0x807F_68A8usize));
    let global_29 = read_u32(platform::rel(0x807F_68ACusize));
    let global_30 = read_u32(platform::rel(0x807F_68B0usize));
    let global_31 = read_u32(platform::rel(0x807F_68B4usize));
    let global_32 = read_u32(platform::rel(0x807F_68B8usize));
    let global_33 = read_u32(platform::rel(0x807F_68BCusize));
    let global_34 = read_u32(platform::rel(0x807F_68C0usize));
    let global_35 = read_u32(platform::rel(0x807F_68C4usize));
    let global_36 = read_u32(platform::rel(0x807F_68C8usize));
    write_u32(stack + 0x18, global_28);
    write_u32(stack + 0x1C, global_29);
    write_u32(stack + 0x20, global_30);
    write_u32(stack + 0x24, global_31);
    write_u32(stack + 0x28, global_32);
    write_u32(stack + 0x2C, global_33);
    write_u32(stack + 0x30, global_34);
    write_u32(stack + 0x34, global_35);
    write_u32(stack + 0x38, global_36);
    let method_call = platform::guest_fn!(platform::rel(0x806B_AAC0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_10 = method_call(platform::rel(0x807F_68C0u32), global_35, global_34, global_33, global_32, global_31, global_30, global_29);
    call2(0x8015_F7C0, platform::rel(0x8082_C83Cu32), platform::rel(0x807F_6924u32));
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    write_u32(platform::rel(0x8082_C848usize), local_38);
    write_u32(platform::rel(0x8082_C84Cusize), local_3c);
    write_u32(platform::rel(0x8082_C850usize), local_40);
    write_u32(platform::rel(0x8082_C854usize), local_2c);
    write_u32(platform::rel(0x8082_C858usize), local_30);
    write_u32(platform::rel(0x8082_C85Cusize), local_34);
    write_u32(platform::rel(0x8082_C860usize), local_20);
    write_u32(platform::rel(0x8082_C864usize), local_24);
    write_u32(platform::rel(0x8082_C868usize), local_28);
    write_u32(platform::rel(0x8082_C83Cusize), platform::rel(0x807F_6940u32));
    write_u32(platform::rel(0x8082_C86Cusize), result_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_12 = method_call(platform::rel(0x8082_C83Cu32), platform::rel(0x806B_C2B0u32), platform::rel(0x8082_C830u32), local_24, local_20, local_34, local_30, local_2c);
    let global_37 = u32::from(read_u8(platform::rel(0x8082_C870usize)));
    let chosen: u32;
    if (global_37 as i8 as u32) == 0 {
        let global_38 = read_f32(platform::rel(0x807C_ACD4usize));
        let global_39 = read_f32(platform::rel(0x807C_ACD8usize));
        let global_40 = read_f32(platform::rel(0x807C_ACDCusize));
        write_f32(stack + 0x10, global_38);
        write_f32(stack + 0x14, global_38);
        write_f32(platform::rel(0x807F_669Cusize), global_38);
        write_f32(platform::rel(0x807F_66A0usize), global_38);
        write_f32(stack + 8, global_39);
        write_f32(stack + 0xC, global_39);
        write_f32(platform::rel(0x807F_66A4usize), global_39);
        write_f32(platform::rel(0x807F_66A8usize), global_39);
        write_f32(stack, global_40);
        write_f32(stack + 4, global_40);
        write_f32(platform::rel(0x807F_66ACusize), global_40);
        write_f32(platform::rel(0x807F_66B0usize), global_40);
        write_u8(platform::rel(0x8082_C870usize), 1);
        chosen = platform::rel(0x807F_6678u32);
    } else {
        chosen = result_12;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806BC250` (`d_basesNP`), 88 bytes.
pub unsafe fn destroy_806bc250(arg3: u32, arg4: u32) {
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
/// - Address: `0x806BC330` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_806bc410_806bc330(this: usize) -> u32 {
    let object_30 = read_u32(this + 0x30) as usize;
    let vtable = read_u32(object_30) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, object_30 as u32);
    let chosen: u32;
    if result == 0 {
        let object_30_2 = read_u32(this + 0x30) as usize;
        let object_30_3 = read_u32(object_30_2 + 0x30) as usize;
        let vtable_2 = read_u32(object_30_3) as usize;
        let method_2 = read_u32(vtable_2 + 0xC) as usize;
        let result_2 = call1(method_2, object_30_3 as u32);
        let chosen_2: u32;
        if result_2 == 0 {
            let object_30_4 = read_u32(object_30_2 + 0x30) as usize;
            let object_30_5 = read_u32(object_30_4 + 0x30) as usize;
            let vtable_3 = read_u32(object_30_5) as usize;
            let method_3 = read_u32(vtable_3 + 0xC) as usize;
            let result_3 = call1(method_3, object_30_5 as u32);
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
                    let method_5 = read_u32(vtable_5 + 0xC) as usize;
                    let result_5 = call1(method_5, object_30_9 as u32);
                    let chosen_5: u32;
                    if result_5 != 0 {
                        chosen_5 = object_30_8 as u32;
                    } else {
                        let field_30 = read_u32(object_30_8 + 0x30);
                        let result_6 = call1(platform::rel(0x806B_C410usize), field_30);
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
/// - Address: `0x806BC580` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806bc580(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806BC680` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_8009af40_806bc680(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8009_AF40, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806BC6E0` (`d_basesNP`), 256 bytes.
pub unsafe fn step_through_8009b400_806bc6e0(this: usize) -> u32 {
    call1(0x8009_B400, this as u32);
    let global = read_f32(platform::rel(0x807C_AD70usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    let result_2 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    write_u8(this + 0x348, result_2 as u8);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x807C_AD28u32));
    call1(0x8008_C330, (this + 0x148) as u32);
    call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, platform::rel(0x807C_AD08u32), platform::rel(0x807C_ACF8u32), platform::rel(0x807C_AD18u32));
    call3(0x8000_D660, (this + 0x604) as u32, 3, 0);
    let field_348 = u32::from(read_u8(this + 0x348));
    write_u32(this + 0xC3C, 0);
    let field_ac = read_f32(this + 0xAC);
    let field_7fbd3e5c = read_u16(((field_348 << 1).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
    write_u32(this + 0xC40, 0);
    let field_b0 = read_f32(this + 0xB0);
    write_u32(this + 0xC44, 0);
    let field_b4 = read_f32(this + 0xB4);
    write_u32(this + 0xC48, 0);
    write_u32(this + 0x380, 2);
    write_u16(this + 0x100, 0);
    write_u16(this + 0x102, field_7fbd3e5c as u16);
    write_u16(this + 0x104, 0);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, u32, u32, f64, f64, f64) -> u32);
    method_call((this + 0x7C) as u32, 2, 0, lfs_f64(field_ac), lfs_f64(field_b0), lfs_f64(field_b4));
    let global_2 = read_f32(platform::rel(0x807C_AD74usize));
    write_f32(this + 0x794, global_2);
    write_f32(this + 0x798, global_2);
    write_f32(this + 0x79C, global_2);
    1
}

/// Runs 16 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806BC840` (`d_basesNP`), 456 bytes.
pub unsafe fn step_through_80170980_806bc840(this: usize) -> u32 {
    // The original's frame of 0xb0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 42]);
    let stack = locals.as_mut_ptr() as usize;
    let field_c3c = read_u32(this + 0xC3C);
    if field_c3c != 0 {
        let field_7c = read_f32(this + 0x7C);
        write_f32(stack + 0x28, field_7c);
        let field_8c = read_f32(this + 0x8C);
        write_f32(stack + 0x2C, field_8c);
        let field_9c = read_f32(this + 0x9C);
        write_f32(stack + 0x30, field_9c);
        let field_80 = read_f32(this + 0x80);
        write_f32(stack + 0x1C, field_80);
        let field_90 = read_f32(this + 0x90);
        write_f32(stack + 0x20, field_90);
        let field_a0 = read_f32(this + 0xA0);
        write_f32(stack + 0x24, field_a0);
        let field_84 = read_f32(this + 0x84);
        write_f32(stack + 0x10, field_84);
        let field_94 = read_f32(this + 0x94);
        write_f32(stack + 0x14, field_94);
        let field_a4 = read_f32(this + 0xA4);
        write_f32(stack + 0x18, field_a4);
        call1(0x8017_0980, (stack + 0x28) as u32);
        call1(0x8017_0980, (stack + 0x1C) as u32);
        call1(0x8017_0980, (stack + 0x10) as u32);
        let local_30 = read_f32(stack + 0x28);
        write_f32(this + 0x7C, local_30);
        let field_102 = u32::from(read_u16(this + 0x102));
        let local_34 = read_f32(stack + 0x2C);
        write_f32(this + 0x8C, local_34);
        let local_38 = read_f32(stack + 0x30);
        write_f32(this + 0x9C, local_38);
        let local_24 = read_f32(stack + 0x1C);
        write_f32(this + 0x80, local_24);
        let local_28 = read_f32(stack + 0x20);
        write_f32(this + 0x90, local_28);
        let local_2c = read_f32(stack + 0x24);
        write_f32(this + 0xA0, local_2c);
        let local_18 = read_f32(stack + 0x10);
        write_f32(this + 0x84, local_18);
        let local_1c = read_f32(stack + 0x14);
        write_f32(this + 0x94, local_1c);
        let local_20 = read_f32(stack + 0x18);
        write_f32(this + 0xA4, local_20);
        write_u16(stack + 0xC, field_102 as u16);
        call2(0x8016_EDD0, (this + 0x7C) as u32, (stack + 0xC) as u32);
    } else {
        let field_ac = read_f32(this + 0xAC);
        let field_b0 = read_f32(this + 0xB0);
        let field_b4 = read_f32(this + 0xB4);
        let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
        method_call((this + 0x7C) as u32, field_ac, field_b0, field_b4);
        let field_104 = u32::from(read_u16(this + 0x104));
        write_u16(stack + 8, field_104 as u16);
        call2(0x8016_EEF0, (this + 0x7C) as u32, (stack + 8) as u32);
        let global = read_f32(platform::rel(0x807C_AD74usize));
        let global_2 = read_f32(platform::rel(0x807C_AD78usize));
        let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
        method_call((stack + 0x68) as u32, global, global_2, global);
        call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x68) as u32, (this + 0x7C) as u32);
        let field_100 = u32::from(read_u16(this + 0x100));
        write_u16(stack + 4, field_100 as u16);
        call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
        let global_3 = read_f32(platform::rel(0x807C_AD74usize));
        let global_4 = read_f32(platform::rel(0x807C_AD7Cusize));
        let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
        method_call((stack + 0x38) as u32, global_3, global_4, global_3);
        call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x38) as u32, (this + 0x7C) as u32);
        let field_102_2 = u32::from(read_u16(this + 0x102));
        write_u16(stack, field_102_2 as u16);
        call2(0x8016_EDD0, (this + 0x7C) as u32, stack as u32);
    }
    call2(0x8016_A170, (this + 0x604) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x604) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x604) as u32, 0);
    let result_16 = call1(0x8009_BEB0, this as u32);
    result_16
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806BCAD0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806bcad0() -> u32 {
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806BCAE0` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8023a0b0_806bcae0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x807F_69B4u32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 0);
    let global = read_f32(platform::rel(0x807C_AD74usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x807C_AD80usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_2);
    let result_5 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    write_u8(this + 0x348, result_5 as u8);
    result_5
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806BCB70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806bcb70() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806BCB80` (`d_basesNP`), 140 bytes.
pub unsafe fn step_through_8006cde0_806bcb80(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_4 != 0 {
        let global = read_f32(platform::rel(0x807C_AD74usize));
        write_f32(this + 0xEC, global);
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x40C) as usize;
    let result_5 = call1(method_2, this as u32);
    let result_6 = call2(0x8009_B980, this as u32, result_5 as i16 as u32);
    result_6
}

/// Returns 2048.
///
/// # Original (untabled)
/// - Address: `0x806BCC10` (`d_basesNP`), 8 bytes.
pub unsafe fn return_2048_806bcc10() -> u32 {
    0x800
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806BCCE0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806bcce0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806BCE50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806bce50() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806BD2E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806bd2e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806BD600` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806bd600() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806BD870` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806bd870() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806BDB60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806bdb60() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806BDD10` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806bdd10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806BDD20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806bdd20() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806BDD30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806bdd30() {
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x806BDD40` (`d_basesNP`), 32 bytes.
pub unsafe fn call_slot_30_806bdd40(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
    let method = read_u32(object_544 + 0x30) as usize;
    let result = call4(method, (this + 0x544) as u32, 0x51A, field_5f0, 0);
    result
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x806BDD60` (`d_basesNP`), 32 bytes.
pub unsafe fn call_slot_30_806bdd60(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
    let method = read_u32(object_544 + 0x30) as usize;
    let result = call4(method, (this + 0x544) as u32, 0x519, field_5f0, 0);
    result
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x806BDD80` (`d_basesNP`), 32 bytes.
pub unsafe fn call_slot_30_806bdd80(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
    let method = read_u32(object_544 + 0x30) as usize;
    let result = call4(method, (this + 0x544) as u32, 0x518, field_5f0, 0);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806BDDA0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_virtual_806bdda0(this: usize) -> u32 {
    let object_5f8 = read_u32(this + 0x5F8) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method = read_u32(vtable + 0x18) as usize;
    let result = call1(method, object_5f8 as u32);
    let chosen: u32;
    if result != 0 {
        let object_544 = read_u32(this + 0x544) as usize;
        let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
        let method_2 = read_u32(object_544 + 0x30) as usize;
        let result_2 = call4(method_2, (this + 0x544) as u32, 0x517, field_5f0, 0);
        chosen = result_2;
    } else {
        let object_544_2 = read_u32(this + 0x544) as usize;
        let field_5f0_2 = read_u16(this + 0x5F0) as i16 as u32;
        let method_3 = read_u32(object_544_2 + 0x30) as usize;
        let result_3 = call4(method_3, (this + 0x544) as u32, 0x516, field_5f0_2, 0);
        chosen = result_3;
    }
    chosen
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x806BDE30` (`d_basesNP`), 32 bytes.
pub unsafe fn call_slot_30_806bde30(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
    let method = read_u32(object_544 + 0x30) as usize;
    let result = call4(method, (this + 0x544) as u32, 0x51C, field_5f0, 0);
    result
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x806BDE50` (`d_basesNP`), 32 bytes.
pub unsafe fn call_slot_30_806bde50(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
    let method = read_u32(object_544 + 0x30) as usize;
    let result = call4(method, (this + 0x544) as u32, 0x51B, field_5f0, 0);
    result
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x806BDE70` (`d_basesNP`), 32 bytes.
pub unsafe fn call_slot_30_806bde70(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
    let method = read_u32(object_544 + 0x30) as usize;
    let result = call4(method, (this + 0x544) as u32, 0x51A, field_5f0, 0);
    result
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x806BDE90` (`d_basesNP`), 32 bytes.
pub unsafe fn call_slot_30_806bde90(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
    let method = read_u32(object_544 + 0x30) as usize;
    let result = call4(method, (this + 0x544) as u32, 0x519, field_5f0, 0);
    result
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x806BDEB0` (`d_basesNP`), 32 bytes.
pub unsafe fn call_slot_30_806bdeb0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
    let method = read_u32(object_544 + 0x30) as usize;
    let result = call4(method, (this + 0x544) as u32, 0x514, field_5f0, 0);
    result
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x806BDED0` (`d_basesNP`), 32 bytes.
pub unsafe fn call_slot_30_806bded0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
    let method = read_u32(object_544 + 0x30) as usize;
    let result = call4(method, (this + 0x544) as u32, 0x513, field_5f0, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806BDEF0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806bdef0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806BDF00` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806bdf00() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806BDF10` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806bdf10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806BDF20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806bdf20() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x806BDF30` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_806bdf30() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x806BDF40` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_806bdf40() -> u32 {
    0
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806BDF50` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806bdf50() -> u32 {
    1
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x806BDF60` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_806bdf60() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x806BDF70` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_806bdf70() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x806BDF80` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_806bdf80() -> u32 {
    0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806BDF90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806bdf90() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806BDFA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806bdfa0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806BDFB0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806bdfb0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806BDFC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806bdfc0() {
}

/// Calls the virtual method in slot `+0x2F8`.
///
/// # Original (untabled)
/// - Address: `0x806BDFD0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2f8_806bdfd0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2F8) as usize;
    let result = call1(method, this as u32);
    result
}

/// Calls the virtual method in slot `+0x2F4`.
///
/// # Original (untabled)
/// - Address: `0x806BDFE0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2f4_806bdfe0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2F4) as usize;
    let result = call1(method, this as u32);
    result
}

/// Returns 40.
///
/// # Original (untabled)
/// - Address: `0x806BDFF0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_40_806bdff0() -> u32 {
    0x28
}

/// Returns 40.
///
/// # Original (untabled)
/// - Address: `0x806BE000` (`d_basesNP`), 8 bytes.
pub unsafe fn return_40_806be000() -> u32 {
    0x28
}

/// Returns 40.
///
/// # Original (untabled)
/// - Address: `0x806BE010` (`d_basesNP`), 8 bytes.
pub unsafe fn return_40_806be010() -> u32 {
    0x28
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806BE020` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806be020() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806BE030` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806be030() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x806BE040` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_806be040() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x806BE050` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_806be050() -> u32 {
    0
}

/// Calls `0x80097EA0`.
///
/// # Original (untabled)
/// - Address: `0x806BE060` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_80097ea0_806be060(arg3: u32) -> u32 {
    call1(0x8009_7EA0, arg3);
    0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806BE090` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806be090() {
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806BE0A0` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_806be0a0() -> u32 {
    let global = read_u16(0x802F_04C2) as i16 as u32;
    global
}

/// Returns 30.
///
/// # Original (untabled)
/// - Address: `0x806BE0B0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_30_806be0b0() -> u32 {
    0x1E
}

/// Stores 3 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806BE0C0` (`d_basesNP`), 32 bytes.
pub unsafe fn copy_into_0_806be0c0(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x807C_ADD4usize));
    let global_2 = read_f32(platform::rel(0x807C_ADD8usize));
    write_f32(this, global);
    write_f32(this + 4, global_2);
    write_f32(this + 8, global);
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806BE0E0` (`d_basesNP`), 12 bytes.
pub unsafe fn get_0_806be0e0() -> f32 {
    let global = read_f32(platform::rel(0x807C_AD80usize));
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806BE0F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806be0f0() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x806BE100` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_806be100() -> u32 {
    0
}

/// Calls `0x801662F0`.
///
/// # Original (untabled)
/// - Address: `0x806BE110` (`d_basesNP`), 40 bytes.
pub unsafe fn call_801662f0_806be110(this: usize) -> u32 {
    let object_6a4 = read_u32(this + 0x6A4) as usize;
    let field_4 = read_u32(object_6a4 + 4);
    if field_4 == 0 {
        return this as u32;
    }
    let global = read_f32(platform::rel(0x807C_AD74usize));
    let method_call = platform::guest_fn!(0x8016_62F0, fn(u32, u32, f32) -> u32);
    let result = method_call((this + 0x67C) as u32, 0, global);
    result
}

/// Calls `0x80166280`.
///
/// # Original (untabled)
/// - Address: `0x806BE140` (`d_basesNP`), 32 bytes.
pub unsafe fn call_80166280_806be140(this: usize) -> u32 {
    let object_6a4 = read_u32(this + 0x6A4) as usize;
    let field_4 = read_u32(object_6a4 + 4);
    if field_4 == 0 {
        return this as u32;
    }
    let result = call2(0x8016_6280, (this + 0x67C) as u32, 0);
    result
}

/// Returns 8192.
///
/// # Original (untabled)
/// - Address: `0x806BE1C0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_8192_806be1c0() -> u32 {
    0x2000
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x806BE1D0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_806be1d0() -> u32 {
    0
}

/// Reads the field at `+0x7A8`.
///
/// # Original (untabled)
/// - Address: `0x806BE1E0` (`d_basesNP`), 8 bytes.
pub unsafe fn get_7a8_806be1e0(this: usize) -> u32 {
    let field_7a8 = read_u32(this + 0x7A8);
    field_7a8
}

/// Runs 15 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806BE1F0` (`d_basesNP`), 1416 bytes.
pub unsafe fn step_through_806be840_806be1f0() -> u32 {
    // The original's frame of 0x120 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 70]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_6E2Cusize));
    let global_2 = read_u32(platform::rel(0x807F_6E30usize));
    let global_3 = read_u32(platform::rel(0x807F_6E34usize));
    let global_4 = read_u32(platform::rel(0x807F_6E38usize));
    let global_5 = read_u32(platform::rel(0x807F_6E3Cusize));
    let global_6 = read_u32(platform::rel(0x807F_6E40usize));
    let global_7 = read_u32(platform::rel(0x807F_6E44usize));
    let global_8 = read_u32(platform::rel(0x807F_6E48usize));
    let global_9 = read_u32(platform::rel(0x807F_6E4Cusize));
    write_u32(stack + 0xD8, global);
    write_u32(stack + 0xDC, global_2);
    write_u32(stack + 0xE0, global_3);
    write_u32(stack + 0xE4, global_4);
    write_u32(stack + 0xE8, global_5);
    write_u32(stack + 0xEC, global_6);
    write_u32(stack + 0xF0, global_7);
    write_u32(stack + 0xF4, global_8);
    write_u32(stack + 0xF8, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x806B_E840usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x807F_6E44u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x8082_C884u32), platform::rel(0x807F_6F28u32));
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x8082_C890usize), local_f8);
    write_u32(platform::rel(0x8082_C894usize), local_fc);
    write_u32(platform::rel(0x8082_C898usize), local_100);
    write_u32(platform::rel(0x8082_C89Cusize), local_ec);
    write_u32(platform::rel(0x8082_C8A0usize), local_f0);
    write_u32(platform::rel(0x8082_C8A4usize), local_f4);
    write_u32(platform::rel(0x8082_C8A8usize), local_e0);
    write_u32(platform::rel(0x8082_C8ACusize), local_e4);
    write_u32(platform::rel(0x8082_C8B0usize), local_e8);
    write_u32(platform::rel(0x8082_C884usize), platform::rel(0x807F_707Cu32));
    write_u32(platform::rel(0x8082_C8B4usize), result);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_C884u32), platform::rel(0x806B_E7E0u32), platform::rel(0x8082_C878u32), platform::rel(0x807F_707Cu32), local_e4, local_e0, local_f4, local_f0);
    let global_10 = read_u32(platform::rel(0x807F_6E50usize));
    let global_11 = read_u32(platform::rel(0x807F_6E54usize));
    let global_12 = read_u32(platform::rel(0x807F_6E58usize));
    let global_13 = read_u32(platform::rel(0x807F_6E5Cusize));
    let global_14 = read_u32(platform::rel(0x807F_6E60usize));
    let global_15 = read_u32(platform::rel(0x807F_6E64usize));
    let global_16 = read_u32(platform::rel(0x807F_6E68usize));
    let global_17 = read_u32(platform::rel(0x807F_6E6Cusize));
    let global_18 = read_u32(platform::rel(0x807F_6E70usize));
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
    method_call(platform::rel(0x8082_C8C8u32), platform::rel(0x807F_6F54u32), platform::rel(0x807F_6E68u32), global_17, global_16, global_15, global_14, global_13);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x8082_C8C8usize), platform::rel(0x807F_70B0u32));
    write_u32(platform::rel(0x8082_C8D4usize), local_d4);
    write_u32(platform::rel(0x8082_C8D8usize), local_d8);
    write_u32(platform::rel(0x8082_C8DCusize), local_dc);
    write_u32(platform::rel(0x8082_C8E0usize), local_c8);
    write_u32(platform::rel(0x8082_C8E4usize), local_cc);
    write_u32(platform::rel(0x8082_C8E8usize), local_d0);
    write_u32(platform::rel(0x8082_C8ECusize), local_bc);
    write_u32(platform::rel(0x8082_C8F0usize), local_c0);
    write_u32(platform::rel(0x8082_C8F4usize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_C8C8u32), platform::rel(0x806B_E780u32), platform::rel(0x8082_C8B8u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_19 = read_u32(platform::rel(0x807F_6E74usize));
    let global_20 = read_u32(platform::rel(0x807F_6E78usize));
    let global_21 = read_u32(platform::rel(0x807F_6E7Cusize));
    let global_22 = read_u32(platform::rel(0x807F_6E80usize));
    let global_23 = read_u32(platform::rel(0x807F_6E84usize));
    let global_24 = read_u32(platform::rel(0x807F_6E88usize));
    let global_25 = read_u32(platform::rel(0x807F_6E8Cusize));
    let global_26 = read_u32(platform::rel(0x807F_6E90usize));
    let global_27 = read_u32(platform::rel(0x807F_6E94usize));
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
    method_call(platform::rel(0x8082_C908u32), platform::rel(0x807F_6F88u32), platform::rel(0x807F_6E8Cu32), global_26, global_25, global_24, global_23, global_22);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x8082_C908usize), platform::rel(0x807F_70B0u32));
    write_u32(platform::rel(0x8082_C914usize), local_b0);
    write_u32(platform::rel(0x8082_C918usize), local_b4);
    write_u32(platform::rel(0x8082_C91Cusize), local_b8);
    write_u32(platform::rel(0x8082_C920usize), local_a4);
    write_u32(platform::rel(0x8082_C924usize), local_a8);
    write_u32(platform::rel(0x8082_C928usize), local_ac);
    write_u32(platform::rel(0x8082_C92Cusize), local_98);
    write_u32(platform::rel(0x8082_C930usize), local_9c);
    write_u32(platform::rel(0x8082_C934usize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_C908u32), platform::rel(0x806B_E780u32), platform::rel(0x8082_C8F8u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_28 = read_u32(platform::rel(0x807F_6E98usize));
    let global_29 = read_u32(platform::rel(0x807F_6E9Cusize));
    let global_30 = read_u32(platform::rel(0x807F_6EA0usize));
    let global_31 = read_u32(platform::rel(0x807F_6EA4usize));
    let global_32 = read_u32(platform::rel(0x807F_6EA8usize));
    let global_33 = read_u32(platform::rel(0x807F_6EACusize));
    let global_34 = read_u32(platform::rel(0x807F_6EB0usize));
    let global_35 = read_u32(platform::rel(0x807F_6EB4usize));
    let global_36 = read_u32(platform::rel(0x807F_6EB8usize));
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
    method_call(platform::rel(0x8082_C948u32), platform::rel(0x807F_6FB8u32), platform::rel(0x807F_6EB0u32), global_35, global_34, global_33, global_32, global_31);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_C948usize), platform::rel(0x807F_70B0u32));
    write_u32(platform::rel(0x8082_C954usize), local_8c);
    write_u32(platform::rel(0x8082_C958usize), local_90);
    write_u32(platform::rel(0x8082_C95Cusize), local_94);
    write_u32(platform::rel(0x8082_C960usize), local_80);
    write_u32(platform::rel(0x8082_C964usize), local_84);
    write_u32(platform::rel(0x8082_C968usize), local_88);
    write_u32(platform::rel(0x8082_C96Cusize), local_74);
    write_u32(platform::rel(0x8082_C970usize), local_78);
    write_u32(platform::rel(0x8082_C974usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_C948u32), platform::rel(0x806B_E780u32), platform::rel(0x8082_C938u32), local_78, local_74, local_88, local_84, local_80);
    let global_37 = read_u32(platform::rel(0x807F_6EBCusize));
    let global_38 = read_u32(platform::rel(0x807F_6EC0usize));
    let global_39 = read_u32(platform::rel(0x807F_6EC4usize));
    let global_40 = read_u32(platform::rel(0x807F_6EC8usize));
    let global_41 = read_u32(platform::rel(0x807F_6ECCusize));
    let global_42 = read_u32(platform::rel(0x807F_6ED0usize));
    let global_43 = read_u32(platform::rel(0x807F_6ED4usize));
    let global_44 = read_u32(platform::rel(0x807F_6ED8usize));
    let global_45 = read_u32(platform::rel(0x807F_6EDCusize));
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
    method_call(platform::rel(0x8082_C988u32), platform::rel(0x807F_6FECu32), platform::rel(0x807F_6ED4u32), global_44, global_43, global_42, global_41, global_40);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_C988usize), platform::rel(0x807F_70B0u32));
    write_u32(platform::rel(0x8082_C994usize), local_68);
    write_u32(platform::rel(0x8082_C998usize), local_6c);
    write_u32(platform::rel(0x8082_C99Cusize), local_70);
    write_u32(platform::rel(0x8082_C9A0usize), local_5c);
    write_u32(platform::rel(0x8082_C9A4usize), local_60);
    write_u32(platform::rel(0x8082_C9A8usize), local_64);
    write_u32(platform::rel(0x8082_C9ACusize), local_50);
    write_u32(platform::rel(0x8082_C9B0usize), local_54);
    write_u32(platform::rel(0x8082_C9B4usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_C988u32), platform::rel(0x806B_E780u32), platform::rel(0x8082_C978u32), local_54, local_50, local_64, local_60, local_5c);
    let global_46 = read_u32(platform::rel(0x807F_6EE0usize));
    let global_47 = read_u32(platform::rel(0x807F_6EE4usize));
    let global_48 = read_u32(platform::rel(0x807F_6EE8usize));
    let global_49 = read_u32(platform::rel(0x807F_6EECusize));
    let global_50 = read_u32(platform::rel(0x807F_6EF0usize));
    let global_51 = read_u32(platform::rel(0x807F_6EF4usize));
    let global_52 = read_u32(platform::rel(0x807F_6EF8usize));
    let global_53 = read_u32(platform::rel(0x807F_6EFCusize));
    let global_54 = read_u32(platform::rel(0x807F_6F00usize));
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
    method_call(platform::rel(0x8082_C9C8u32), platform::rel(0x807F_7028u32), platform::rel(0x807F_6EF8u32), global_53, global_52, global_51, global_50, global_49);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_C9C8usize), platform::rel(0x807F_70B0u32));
    write_u32(platform::rel(0x8082_C9D4usize), local_44);
    write_u32(platform::rel(0x8082_C9D8usize), local_48);
    write_u32(platform::rel(0x8082_C9DCusize), local_4c);
    write_u32(platform::rel(0x8082_C9E0usize), local_38);
    write_u32(platform::rel(0x8082_C9E4usize), local_3c);
    write_u32(platform::rel(0x8082_C9E8usize), local_40);
    write_u32(platform::rel(0x8082_C9ECusize), local_2c);
    write_u32(platform::rel(0x8082_C9F0usize), local_30);
    write_u32(platform::rel(0x8082_C9F4usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_C9C8u32), platform::rel(0x806B_E780u32), platform::rel(0x8082_C9B8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_55 = read_u32(platform::rel(0x807F_6F04usize));
    let global_56 = read_u32(platform::rel(0x807F_6F08usize));
    let global_57 = read_u32(platform::rel(0x807F_6F0Cusize));
    let global_58 = read_u32(platform::rel(0x807F_6F10usize));
    let global_59 = read_u32(platform::rel(0x807F_6F14usize));
    let global_60 = read_u32(platform::rel(0x807F_6F18usize));
    let global_61 = read_u32(platform::rel(0x807F_6F1Cusize));
    let global_62 = read_u32(platform::rel(0x807F_6F20usize));
    let global_63 = read_u32(platform::rel(0x807F_6F24usize));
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
    method_call(platform::rel(0x8082_CA08u32), platform::rel(0x807F_7050u32), platform::rel(0x807F_6F1Cu32), global_62, global_61, global_60, global_59, global_58);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_CA08usize), platform::rel(0x807F_70B0u32));
    write_u32(platform::rel(0x8082_CA14usize), local_20);
    write_u32(platform::rel(0x8082_CA18usize), local_24);
    write_u32(platform::rel(0x8082_CA1Cusize), local_28);
    write_u32(platform::rel(0x8082_CA20usize), local_14);
    write_u32(platform::rel(0x8082_CA24usize), local_18);
    write_u32(platform::rel(0x8082_CA28usize), local_1c);
    write_u32(platform::rel(0x8082_CA2Cusize), global_55);
    write_u32(platform::rel(0x8082_CA30usize), local_c);
    write_u32(platform::rel(0x8082_CA34usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_15 = method_call(platform::rel(0x8082_CA08u32), platform::rel(0x806B_E780u32), platform::rel(0x8082_C9F8u32), local_c, global_55, local_1c, local_18, local_14);
    result_15
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806BE850` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_806be930_806be850(this: usize) -> u32 {
    let object_30 = read_u32(this + 0x30) as usize;
    let vtable = read_u32(object_30) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, object_30 as u32);
    let chosen: u32;
    if result == 0 {
        let object_30_2 = read_u32(this + 0x30) as usize;
        let object_30_3 = read_u32(object_30_2 + 0x30) as usize;
        let vtable_2 = read_u32(object_30_3) as usize;
        let method_2 = read_u32(vtable_2 + 0xC) as usize;
        let result_2 = call1(method_2, object_30_3 as u32);
        let chosen_2: u32;
        if result_2 == 0 {
            let object_30_4 = read_u32(object_30_2 + 0x30) as usize;
            let object_30_5 = read_u32(object_30_4 + 0x30) as usize;
            let vtable_3 = read_u32(object_30_5) as usize;
            let method_3 = read_u32(vtable_3 + 0xC) as usize;
            let result_3 = call1(method_3, object_30_5 as u32);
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
                    let method_5 = read_u32(vtable_5 + 0xC) as usize;
                    let result_5 = call1(method_5, object_30_9 as u32);
                    let chosen_5: u32;
                    if result_5 != 0 {
                        chosen_5 = object_30_8 as u32;
                    } else {
                        let field_30 = read_u32(object_30_8 + 0x30);
                        let result_6 = call1(platform::rel(0x806B_E930usize), field_30);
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
/// - Address: `0x806BEAA0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806beaa0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806BED40` (`d_basesNP`), 280 bytes.
pub unsafe fn step_through_800e8160_806bed40(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x800E_8160, arg3.wrapping_add(0x614), 0xFFFF_FFFF);
        call4(0x802D_CA98, arg3.wrapping_add(0x5E4), platform::rel(0x8065_71A0u32), 0x18, 2);
        if arg3.wrapping_add(0x5C8) != 0 {
            if arg3.wrapping_add(0x5C8) != 0 {
                call2(0x802B_E7C0, arg3.wrapping_add(0x5D4), 0xFFFF_FFFF);
                call2(0x802B_E7C0, arg3.wrapping_add(0x5C8), 0);
            }
        }
        call2(0x800E_8160, arg3.wrapping_add(0x5B0), 0xFFFF_FFFF);
        call4(0x802D_CA98, arg3.wrapping_add(0x580), platform::rel(0x8068_5BA0u32), 0x18, 2);
        if arg3.wrapping_add(0x564) != 0 {
            if arg3.wrapping_add(0x564) != 0 {
                call2(0x802B_E7C0, arg3.wrapping_add(0x570), 0xFFFF_FFFF);
                call2(0x802B_E7C0, arg3.wrapping_add(0x564), 0);
            }
        }
        call2(0x8007_F810, arg3.wrapping_add(0x480), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x434), 0xFFFF_FFFF);
        call2(0x8016_A780, arg3.wrapping_add(0x414), 0xFFFF_FFFF);
        call2(0x8006_7270, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806BEE60` (`d_basesNP`), 80 bytes.
pub unsafe fn step_through_806bef30_806bee60(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x806B_EF30usize), this as u32);
    call1(0x8007_FDA0, (this + 0x480) as u32);
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806BEFD0` (`d_basesNP`), 176 bytes.
pub unsafe fn step_through_8016a7f0_806befd0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8037_7C48);
    call6(0x8016_A7F0, (this + 0x414) as u32, 0xFFFF_FFFF, global, 0, 0x20, 0);
    let global_2 = read_u32(0x8042_A038);
    let result_2 = call3(0x800D_F180, global_2.wrapping_add(4), platform::rel(0x807F_710Cu32), platform::rel(0x807F_70F4u32));
    write_u32(this + 0x430, result_2);
    let result_3 = call2(0x8023_9E30, (this + 0x430) as u32, platform::rel(0x807F_710Cu32));
    write_u32(stack, result_3);
    call6(0x8016_9D90, (this + 0x434) as u32, stack as u32, (this + 0x414) as u32, 0x12B, 1, 0);
    call1(0x8006_4BF0, (this + 0x434) as u32);
    let result_6 = call1(0x8016_A8E0, (this + 0x414) as u32);
    result_6
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x806BF160` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_8007f950_806bf160(arg3: u32) -> u32 {
    call1(0x8007_F950, arg3.wrapping_add(0x480));
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x806BF190` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_806bf190(this: usize) -> u32 {
    let object_434 = read_u32(this + 0x434) as usize;
    let method = read_u32(object_434 + 0x14) as usize;
    call1(method, (this + 0x434) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806BF330` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806bf330() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806BF3A0` (`d_basesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_806bf3a0() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_73D4usize));
    let global_2 = read_u32(platform::rel(0x807F_73E0usize));
    let global_3 = read_u32(platform::rel(0x807F_73D8usize));
    let global_4 = read_u32(platform::rel(0x807F_73DCusize));
    let global_5 = read_u32(platform::rel(0x807F_73E4usize));
    let global_6 = read_u32(platform::rel(0x807F_73E8usize));
    let global_7 = read_u32(platform::rel(0x807F_73ECusize));
    let global_8 = read_u32(platform::rel(0x807F_73F0usize));
    let global_9 = read_u32(platform::rel(0x807F_73F4usize));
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
    method_call(platform::rel(0x8082_CA48u32), platform::rel(0x807F_73F8u32), platform::rel(0x807F_73ECu32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_CA48usize), platform::rel(0x807F_7428u32));
    write_u32(platform::rel(0x8082_CA54usize), local_20);
    write_u32(platform::rel(0x8082_CA58usize), local_24);
    write_u32(platform::rel(0x8082_CA5Cusize), local_28);
    write_u32(platform::rel(0x8082_CA60usize), local_14);
    write_u32(platform::rel(0x8082_CA64usize), local_18);
    write_u32(platform::rel(0x8082_CA68usize), local_1c);
    write_u32(platform::rel(0x8082_CA6Cusize), local_8);
    write_u32(platform::rel(0x8082_CA70usize), local_c);
    write_u32(platform::rel(0x8082_CA74usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x8082_CA48u32), platform::rel(0x806B_F4B0u32), platform::rel(0x8082_CA38u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806BF510` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806bf510(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806BF5A0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806bf5a0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 29 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806BF8C0` (`d_basesNP`), 572 bytes.
pub unsafe fn step_through_800e8160_806bf8c0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x800E_8160, arg3.wrapping_add(0x8BC), 0xFFFF_FFFF);
        call4(0x802D_CA98, arg3.wrapping_add(0x85C), platform::rel(0x8065_71A0u32), 0x18, 4);
        if arg3.wrapping_add(0x840) != 0 {
            if arg3.wrapping_add(0x840) != 0 {
                call2(0x802B_E7C0, arg3.wrapping_add(0x84C), 0xFFFF_FFFF);
                call2(0x802B_E7C0, arg3.wrapping_add(0x840), 0);
            }
        }
        call2(0x800E_8160, arg3.wrapping_add(0x828), 0xFFFF_FFFF);
        call4(0x802D_CA98, arg3.wrapping_add(0x7C8), platform::rel(0x8065_71A0u32), 0x18, 4);
        if arg3.wrapping_add(0x7AC) != 0 {
            if arg3.wrapping_add(0x7AC) != 0 {
                call2(0x802B_E7C0, arg3.wrapping_add(0x7B8), 0xFFFF_FFFF);
                call2(0x802B_E7C0, arg3.wrapping_add(0x7AC), 0);
            }
        }
        call2(0x800E_8160, arg3.wrapping_add(0x794), 0xFFFF_FFFF);
        call4(0x802D_CA98, arg3.wrapping_add(0x734), platform::rel(0x8068_5BA0u32), 0x18, 4);
        if arg3.wrapping_add(0x718) != 0 {
            if arg3.wrapping_add(0x718) != 0 {
                call2(0x802B_E7C0, arg3.wrapping_add(0x724), 0xFFFF_FFFF);
                call2(0x802B_E7C0, arg3.wrapping_add(0x718), 0);
            }
        }
        call2(0x800E_8160, arg3.wrapping_add(0x700), 0xFFFF_FFFF);
        call4(0x802D_CA98, arg3.wrapping_add(0x6A0), platform::rel(0x8068_5BA0u32), 0x18, 4);
        if arg3.wrapping_add(0x684) != 0 {
            if arg3.wrapping_add(0x684) != 0 {
                call2(0x802B_E7C0, arg3.wrapping_add(0x690), 0xFFFF_FFFF);
                call2(0x802B_E7C0, arg3.wrapping_add(0x684), 0);
            }
        }
        call2(0x800E_8160, arg3.wrapping_add(0x66C), 0xFFFF_FFFF);
        call4(0x802D_CA98, arg3.wrapping_add(0x63C), platform::rel(0x8065_71A0u32), 0x18, 2);
        if arg3.wrapping_add(0x620) != 0 {
            if arg3.wrapping_add(0x620) != 0 {
                call2(0x802B_E7C0, arg3.wrapping_add(0x62C), 0xFFFF_FFFF);
                call2(0x802B_E7C0, arg3.wrapping_add(0x620), 0);
            }
        }
        call2(0x800E_8160, arg3.wrapping_add(0x608), 0xFFFF_FFFF);
        call4(0x802D_CA98, arg3.wrapping_add(0x5D8), platform::rel(0x8068_5BA0u32), 0x18, 2);
        if arg3.wrapping_add(0x5BC) != 0 {
            if arg3.wrapping_add(0x5BC) != 0 {
                call2(0x802B_E7C0, arg3.wrapping_add(0x5C8), 0xFFFF_FFFF);
                call2(0x802B_E7C0, arg3.wrapping_add(0x5BC), 0);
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

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806BFB00` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_virtual_806bfb00(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x298) as usize;
    call1(method, this as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0x29C) as usize;
    call1(method_2, this as u32);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_3 + 0xD4) as usize;
    call2(method_3, this as u32, platform::rel(0x8082_CA84u32));
    let object_394 = read_u32(this + 0x394) as usize;
    let method_4 = read_u32(object_394 + 0x1C) as usize;
    call1(method_4, (this + 0x394) as u32);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806BFC70` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_802be540_806bfc70(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_AE5Cusize));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x8D4, field_ac);
    write_f32(this + 0x8D8, field_b0);
    write_f32(this + 0x8DC, field_b4);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    let method_call = platform::guest_fn!(0x802B_E540, fn(u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x8E0) as u32, platform::rel(0x807C_AE58u32), field_b0, field_ac, global);
    call1(0x802B_E540, (this + 0x910) as u32);
    write_u32(this + 0x940, 0);
    call1(platform::rel(0x806B_FF00usize), this as u32);
    call1(platform::rel(0x806C_0010usize), this as u32);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806BFD00` (`d_basesNP`), 72 bytes.
pub unsafe fn step_through_806bfd50_806bfd00(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x806B_FD50usize), this as u32);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x806BFED0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_806bfed0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806C0220` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806c0220() -> u32 {
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C0230` (`d_basesNP`), 168 bytes.
pub unsafe fn step_through_8023a0b0_806c0230(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x807F_7480u32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, stack as u32, 0);
    let global = read_f32(platform::rel(0x807C_AE88usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x544) as u32, (this + 0x584) as u32, global);
    let global_2 = read_f32(platform::rel(0x807C_AEACusize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x584) as u32, global_2);
    let global_3 = read_f32(platform::rel(0x807C_AEACusize));
    let method_call = platform::guest_fn!(0x800E_81C0, fn(u32, u32, f32) -> u32);
    method_call((this + 0x608) as u32, 2, global_3);
    let global_4 = read_f32(platform::rel(0x807C_AEACusize));
    let method_call = platform::guest_fn!(0x800E_81C0, fn(u32, u32, f32) -> u32);
    method_call((this + 0x66C) as u32, 2, global_4);
    let global_5 = read_f32(platform::rel(0x807C_AE6Cusize));
    write_f32(this + 0x66C, global_5);
    platform::rel(0x807C_AE58u32)
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C02E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c02e0() {
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C02F0` (`d_basesNP`), 180 bytes.
pub unsafe fn step_through_800e81e0_806c02f0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    call1(0x800E_81E0, (this + 0x608) as u32);
    let field_608 = read_f32(this + 0x608);
    let method_call = platform::guest_fn!(0x800E_85A0, fn(u32, f32) -> f32);
    let result_3 = method_call((this + 0x5BC) as u32, field_608);
    let field_8d8 = read_f32(this + 0x8D8);
    write_f32(this + 0xB0, fadds(f64::from(field_8d8), f64::from(result_3)));
    call1(0x800E_81E0, (this + 0x66C) as u32);
    let field_66c = read_f32(this + 0x66C);
    let method_call = platform::guest_fn!(0x800E_8370, fn(u32, f32) -> u32);
    let result_5 = method_call((this + 0x620) as u32, field_66c);
    write_u16(this + 0x100, result_5 as u16);
    let field_0 = read_u32(this);
    let global = read_u32(0x8042_9D60);
    call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
    let result_7 = call5(0x8019_9390, global, 0x5C3, field_0, stack as u32, 0);
    result_7
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C03B0` (`d_basesNP`), 180 bytes.
pub unsafe fn step_through_800e81a0_806c03b0(this: usize) -> u32 {
    let field_6b4 = read_f32(this + 0x6B4);
    let field_6fc = read_f32(this + 0x6FC);
    let method_call = platform::guest_fn!(0x800E_81A0, fn(u32, f32, f32) -> u32);
    method_call((this + 0x700) as u32, field_6b4, field_6fc);
    let field_748 = read_f32(this + 0x748);
    let field_790 = read_f32(this + 0x790);
    let method_call = platform::guest_fn!(0x800E_81A0, fn(u32, f32, f32) -> u32);
    method_call((this + 0x794) as u32, field_748, field_790);
    let field_7dc = read_f32(this + 0x7DC);
    let field_824 = read_f32(this + 0x824);
    let method_call = platform::guest_fn!(0x800E_81A0, fn(u32, f32, f32) -> u32);
    method_call((this + 0x828) as u32, field_7dc, field_824);
    let field_870 = read_f32(this + 0x870);
    let field_8b8 = read_f32(this + 0x8B8);
    let method_call = platform::guest_fn!(0x800E_81A0, fn(u32, f32, f32) -> u32);
    method_call((this + 0x8BC) as u32, field_870, field_8b8);
    let global = read_f32(platform::rel(0x807C_AEACusize));
    let method_call = platform::guest_fn!(0x800E_81C0, fn(u32, u32, f32) -> u32);
    method_call((this + 0x700) as u32, 0, global);
    let global_2 = read_f32(platform::rel(0x807C_AEACusize));
    let method_call = platform::guest_fn!(0x800E_81C0, fn(u32, u32, f32) -> u32);
    method_call((this + 0x794) as u32, 0, global_2);
    let global_3 = read_f32(platform::rel(0x807C_AEACusize));
    let method_call = platform::guest_fn!(0x800E_81C0, fn(u32, u32, f32) -> u32);
    method_call((this + 0x828) as u32, 0, global_3);
    let global_4 = read_f32(platform::rel(0x807C_AEACusize));
    let method_call = platform::guest_fn!(0x800E_81C0, fn(u32, u32, f32) -> u32);
    let result_8 = method_call((this + 0x8BC) as u32, 0, global_4);
    result_8
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C0470` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c0470() {
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C0480` (`d_basesNP`), 360 bytes.
pub unsafe fn step_through_800e81e0_806c0480(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    call1(0x800E_81E0, (this + 0x608) as u32);
    call1(0x800E_81E0, (this + 0x66C) as u32);
    call1(0x800E_81E0, (this + 0x700) as u32);
    call1(0x800E_81E0, (this + 0x794) as u32);
    call1(0x800E_81E0, (this + 0x828) as u32);
    call1(0x800E_81E0, (this + 0x8BC) as u32);
    let field_700 = read_f32(this + 0x700);
    let method_call = platform::guest_fn!(0x800E_85A0, fn(u32, f32) -> f32);
    let result_8 = method_call((this + 0x684) as u32, field_700);
    let field_8d4 = read_f32(this + 0x8D4);
    let field_794 = read_f32(this + 0x794);
    let field_608 = read_f32(this + 0x608);
    write_f32(this + 0xAC, fadds(f64::from(field_8d4), f64::from(result_8)));
    let method_call = platform::guest_fn!(0x800E_85A0, fn(u32, f32, f32) -> f32);
    let result_9 = method_call((this + 0x718) as u32, field_794, field_794);
    let method_call = platform::guest_fn!(0x800E_85A0, fn(u32, f32) -> f32);
    let result_10 = method_call((this + 0x5BC) as u32, field_608);
    let field_8d8 = read_f32(this + 0x8D8);
    let field_828 = read_f32(this + 0x828);
    write_f32(this + 0xB0, fadds(f64::from(fadds(f64::from(field_8d8), f64::from(result_10))), f64::from(result_9)));
    let method_call = platform::guest_fn!(0x800E_8370, fn(u32, f32, f32) -> u32);
    let result_11 = method_call((this + 0x7AC) as u32, field_828, field_828);
    write_u16(this + 0x100, result_11 as u16);
    let field_8bc = read_f32(this + 0x8BC);
    let method_call = platform::guest_fn!(0x800E_8370, fn(u32, f32) -> u32);
    let result_12 = method_call((this + 0x840) as u32, field_8bc);
    let global = read_f32(platform::rel(0x807C_AEB4usize));
    let field_8d8_2 = read_f32(this + 0x8D8);
    let field_b0 = read_f32(this + 0xB0);
    write_u16(this + 0x102, result_12.wrapping_add(0x900) as u16);
    if field_b0 > fadds(f64::from(global), f64::from(field_8d8_2)) {
        write_u32(this + 0x940, 1);
    }
    let field_0 = read_u32(this);
    let global_2 = read_u32(0x8042_9D60);
    let method_call = platform::guest_fn!(0x8006_A4B0, fn(u32, u32, f32, f32) -> u32);
    method_call(stack as u32, (this + 0xAC) as u32, global, field_b0);
    let result_14 = call6(0x8019_95A0, global_2, 0x5C3, field_0, stack as u32, 1, 0);
    result_14
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C05F0` (`d_basesNP`), 480 bytes.
pub unsafe fn step_through_806bf660_806c05f0() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_779Cusize));
    let global_2 = read_u32(platform::rel(0x807F_77A0usize));
    let global_3 = read_u32(platform::rel(0x807F_77A4usize));
    let global_4 = read_u32(platform::rel(0x807F_77A8usize));
    let global_5 = read_u32(platform::rel(0x807F_77ACusize));
    let global_6 = read_u32(platform::rel(0x807F_77B0usize));
    let global_7 = read_u32(platform::rel(0x807F_77B4usize));
    let global_8 = read_u32(platform::rel(0x807F_77B8usize));
    let global_9 = read_u32(platform::rel(0x807F_77BCusize));
    write_u32(stack + 0x24, global);
    write_u32(stack + 0x28, global_2);
    write_u32(stack + 0x2C, global_3);
    write_u32(stack + 0x30, global_4);
    write_u32(stack + 0x34, global_5);
    write_u32(stack + 0x38, global_6);
    write_u32(stack + 0x3C, global_7);
    write_u32(stack + 0x40, global_8);
    write_u32(stack + 0x44, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x806B_F660usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x807F_77B4u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x8082_CA84u32), platform::rel(0x807F_77E4u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_CA90usize), local_44);
    write_u32(platform::rel(0x8082_CA94usize), local_48);
    write_u32(platform::rel(0x8082_CA98usize), local_4c);
    write_u32(platform::rel(0x8082_CA9Cusize), local_38);
    write_u32(platform::rel(0x8082_CAA0usize), local_3c);
    write_u32(platform::rel(0x8082_CAA4usize), local_40);
    write_u32(platform::rel(0x8082_CAA8usize), local_2c);
    write_u32(platform::rel(0x8082_CAACusize), local_30);
    write_u32(platform::rel(0x8082_CAB0usize), local_34);
    write_u32(platform::rel(0x8082_CA84usize), platform::rel(0x807F_7844u32));
    write_u32(platform::rel(0x8082_CAB4usize), result);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_CA84u32), platform::rel(0x806C_0830u32), platform::rel(0x8082_CA78u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x807F_77C0usize));
    let global_11 = read_u32(platform::rel(0x807F_77C4usize));
    let global_12 = read_u32(platform::rel(0x807F_77C8usize));
    let global_13 = read_u32(platform::rel(0x807F_77CCusize));
    let global_14 = read_u32(platform::rel(0x807F_77D0usize));
    let global_15 = read_u32(platform::rel(0x807F_77D4usize));
    let global_16 = read_u32(platform::rel(0x807F_77D8usize));
    let global_17 = read_u32(platform::rel(0x807F_77DCusize));
    let global_18 = read_u32(platform::rel(0x807F_77E0usize));
    write_u32(stack, global_10);
    write_u32(stack + 4, global_11);
    write_u32(stack + 8, global_12);
    write_u32(stack + 0xC, global_13);
    write_u32(stack + 0x10, global_14);
    write_u32(stack + 0x14, global_15);
    write_u32(stack + 0x18, global_16);
    write_u32(stack + 0x1C, global_17);
    write_u32(stack + 0x20, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x806B_F670usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x807F_77D8u32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x8082_CAC4u32), platform::rel(0x807F_7814u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_CAD0usize), local_20);
    write_u32(platform::rel(0x8082_CAD4usize), local_24);
    write_u32(platform::rel(0x8082_CAD8usize), local_28);
    write_u32(platform::rel(0x8082_CADCusize), local_14);
    write_u32(platform::rel(0x8082_CAE0usize), local_18);
    write_u32(platform::rel(0x8082_CAE4usize), local_1c);
    write_u32(platform::rel(0x8082_CAE8usize), local_8);
    write_u32(platform::rel(0x8082_CAECusize), local_c);
    write_u32(platform::rel(0x8082_CAF0usize), local_10);
    write_u32(platform::rel(0x8082_CAC4usize), platform::rel(0x807F_7844u32));
    write_u32(platform::rel(0x8082_CAF4usize), result_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8082_CAC4u32), platform::rel(0x806C_0830u32), platform::rel(0x8082_CAB8u32), local_c, local_8, local_1c, local_18, local_14);
    result_6
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C0890` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_806c0970_806c0890(this: usize) -> u32 {
    let object_30 = read_u32(this + 0x30) as usize;
    let vtable = read_u32(object_30) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, object_30 as u32);
    let chosen: u32;
    if result == 0 {
        let object_30_2 = read_u32(this + 0x30) as usize;
        let object_30_3 = read_u32(object_30_2 + 0x30) as usize;
        let vtable_2 = read_u32(object_30_3) as usize;
        let method_2 = read_u32(vtable_2 + 0xC) as usize;
        let result_2 = call1(method_2, object_30_3 as u32);
        let chosen_2: u32;
        if result_2 == 0 {
            let object_30_4 = read_u32(object_30_2 + 0x30) as usize;
            let object_30_5 = read_u32(object_30_4 + 0x30) as usize;
            let vtable_3 = read_u32(object_30_5) as usize;
            let method_3 = read_u32(vtable_3 + 0xC) as usize;
            let result_3 = call1(method_3, object_30_5 as u32);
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
                    let method_5 = read_u32(vtable_5 + 0xC) as usize;
                    let result_5 = call1(method_5, object_30_9 as u32);
                    let chosen_5: u32;
                    if result_5 != 0 {
                        chosen_5 = object_30_8 as u32;
                    } else {
                        let field_30 = read_u32(object_30_8 + 0x30);
                        let result_6 = call1(platform::rel(0x806C_0970usize), field_30);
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
/// - Address: `0x806C0AE0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806c0ae0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 22 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C14A0` (`d_basesNP`), 244 bytes.
pub unsafe fn step_through_806c0ed0_806c14a0(this: usize) -> u32 {
    let result = call1(platform::rel(0x806C_0ED0usize), this as u32);
    if result == 0 {
        let result_2 = call2(0x8006_4F50, this as u32, 0);
        if result_2 == 0 {
            let method_call = platform::guest_fn!(platform::rel(0x806C_0F00usize), fn(u32) -> f32);
            let result_3 = method_call(this as u32);
            let field_104 = read_u16(this + 0x104) as i16 as u32;
            call2(platform::rel(0x806C_1040usize), this as u32, field_104);
            let global = read_f32(platform::rel(0x807C_AF90usize));
            let chosen: u32;
            if result_3 >= global {
                let global_2 = read_f32(platform::rel(0x807C_AF94usize));
                if !(result_3 <= global_2) {
                    if 0 != 0 {
                        call1(0x800D_23B0, (this + 0x3FC) as u32);
                    } else {
                        if result != 0 {
                            call1(platform::rel(0x806C_12F0usize), this as u32);
                        } else {
                            call1(0x800D_2400, (this + 0x3FC) as u32);
                        }
                    }
                    call1(0x800D_2690, (this + 0x3FC) as u32);
                    return 1;
                }
                chosen = 1;
            } else {
                chosen = 0;
            }
            if chosen != 0 {
                call1(0x800D_23B0, (this + 0x3FC) as u32);
            } else {
                if result != 0 {
                    call1(platform::rel(0x806C_12F0usize), this as u32);
                } else {
                    call1(0x800D_2400, (this + 0x3FC) as u32);
                }
            }
            call1(0x800D_2690, (this + 0x3FC) as u32);
            return 1;
        }
    } else {
        let method_call = platform::guest_fn!(platform::rel(0x806C_0F00usize), fn(u32) -> f32);
        let result_13 = method_call(this as u32);
        let field_104_2 = read_u16(this + 0x104) as i16 as u32;
        call2(platform::rel(0x806C_1040usize), this as u32, field_104_2);
        let global_3 = read_f32(platform::rel(0x807C_AF90usize));
        let chosen_2: u32;
        if result_13 >= global_3 {
            let global_4 = read_f32(platform::rel(0x807C_AF94usize));
            if !(result_13 <= global_4) {
                if 0 != 0 {
                    call1(0x800D_23B0, (this + 0x3FC) as u32);
                } else {
                    if result != 0 {
                        call1(platform::rel(0x806C_12F0usize), this as u32);
                    } else {
                        call1(0x800D_2400, (this + 0x3FC) as u32);
                    }
                }
                call1(0x800D_2690, (this + 0x3FC) as u32);
                return 1;
            }
            chosen_2 = 1;
        } else {
            chosen_2 = 0;
        }
        if chosen_2 != 0 {
            call1(0x800D_23B0, (this + 0x3FC) as u32);
        } else {
            if result != 0 {
                call1(platform::rel(0x806C_12F0usize), this as u32);
            } else {
                call1(0x800D_2400, (this + 0x3FC) as u32);
            }
        }
        call1(0x800D_2690, (this + 0x3FC) as u32);
    }
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C15A0` (`d_basesNP`), 108 bytes.
pub unsafe fn step_through_801c0bd0_806c15a0(this: usize) -> u32 {
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_ac, field_b0, field_b4);
    call2(0x8016_A170, (this + 0x3BC) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x3BC) as u32, (this + 0xDC) as u32);
    let object_3bc = read_u32(this + 0x3BC) as usize;
    let method = read_u32(object_3bc + 0x14) as usize;
    call1(method, (this + 0x3BC) as u32);
    1
}

/// Computes a result from memory.
///
/// # Original (untabled)
/// - Address: `0x806C1610` (`d_basesNP`), 12 bytes.
pub unsafe fn query_0_806c1610(this: usize) -> u32 {
    let object_30 = read_u32(this + 0x30) as usize;
    let field_0 = read_u16(object_30) as i16 as u32;
    field_0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x806C1620` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_806c1620() -> u32 {
    0
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C1630` (`d_basesNP`), 168 bytes.
pub unsafe fn step_through_802dca98_806c1630(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        call4(0x802D_CA98, (this + 0x43C) as u32, platform::rel(0x8060_1D10u32), 8, 0x11);
        if ((this + 0x3FC) as u32) != 0 {
            if ((this + 0x3FC) as u32) != 0 {
                write_u32(this + 0x3FC, platform::rel(0x807F_7A80u32));
                call2(0x800D_2400, (this + 0x3FC) as u32, platform::rel(0x807F_7A80u32));
            }
        }
        call2(0x8016_9D20, (this + 0x3BC) as u32, 0xFFFF_FFFF);
        call2(0x8006_9060, (this + 0x39C) as u32, 0xFFFF_FFFF);
        call2(0x8006_42B0, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x806C16E0` (`d_basesNP`), 248 bytes.
pub unsafe fn create_806c16e0() -> u32 {
    let result = call1(0x8016_28C0, 0x6D8);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807F_7D88u32));
        call2(0x8006_9020, result.wrapping_add(0x3D0), platform::rel(0x807F_7D88u32));
        write_u32(result.wrapping_add(0x3EC) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x3F0));
        write_u32(result.wrapping_add(0x430) as usize, 0);
        write_u32(result.wrapping_add(0x434) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x438) as usize, 0);
        write_u32(result.wrapping_add(0x43C) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x440));
        write_u32(result.wrapping_add(0x434) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x45C) as usize, 0);
        write_u32(result.wrapping_add(0x460) as usize, 0);
        call1(0x802D_7AA0, result.wrapping_add(0x488));
        write_u32(result.wrapping_add(0x488) as usize, 0x8032_9958);
        write_u32(result.wrapping_add(0x59C) as usize, 0);
        write_u32(result.wrapping_add(0x5A0) as usize, 0);
        write_u8(result.wrapping_add(0x5A4) as usize, 0);
        write_u8(result.wrapping_add(0x5A5) as usize, 0);
        write_u32(result.wrapping_add(0x5A8) as usize, 0);
        write_u32(result.wrapping_add(0x5AC) as usize, 0);
        call1(0x802D_7AA0, result.wrapping_add(0x5B0));
        write_u32(result.wrapping_add(0x5B0) as usize, 0x8032_9958);
        write_u32(result.wrapping_add(0x6C4) as usize, 0);
        write_u32(result.wrapping_add(0x6C8) as usize, 0);
        write_u8(result.wrapping_add(0x6CC) as usize, 0);
        write_u8(result.wrapping_add(0x6CD) as usize, 0);
        write_u32(result.wrapping_add(0x6D0) as usize, 0);
        write_u32(result.wrapping_add(0x6D4) as usize, 0);
    }
    result
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C1950` (`d_basesNP`), 328 bytes.
pub unsafe fn step_through_800690c0_806c1950(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8037_7C48);
    call5(0x8006_90C0, (this + 0x3D0) as u32, 0xFFFF_FFFF, global, 0, 0x20);
    let global_2 = read_u32(0x8042_A038);
    let result_2 = call3(0x800D_F180, global_2.wrapping_add(4), platform::rel(0x807F_7B28u32), platform::rel(0x807F_7B0Cu32));
    let field_484 = read_u32(this + 0x484);
    write_u32(this + 0x3EC, result_2);
    let field_7f80851c = read_u32(((field_484 << 2).wrapping_add(platform::rel(0x807F_7AE4u32))) as usize);
    let result_3 = call2(0x8023_9E30, (this + 0x3EC) as u32, field_7f80851c);
    write_u32(stack + 8, result_3);
    call6(0x8016_9D90, (this + 0x3F0) as u32, (stack + 8) as u32, (this + 0x3D0) as u32, 0x224, 1, 0);
    call1(0x8006_4BE0, (this + 0x3F0) as u32);
    let field_484_2 = read_u32(this + 0x484);
    let field_7f808508 = read_u32(((field_484_2 << 2).wrapping_add(platform::rel(0x807F_7AF8u32))) as usize);
    let result_6 = call2(0x8023_A270, (this + 0x3EC) as u32, field_7f808508);
    write_u32(this + 0x430, result_6);
    write_u32(stack, result_6);
    write_u32(stack + 4, result_3);
    call6(0x8016_7420, (this + 0x434) as u32, (stack + 4) as u32, stack as u32, (this + 0x3D0) as u32, 0, 1);
    let field_430 = read_u32(this + 0x430);
    write_u32(stack + 0xC, field_430);
    call5(0x8016_7800, (this + 0x434) as u32, (this + 0x3F0) as u32, (stack + 0xC) as u32, 0, 0);
    call3(0x8016_7B60, (this + 0x434) as u32, 0, 0);
    let global_3 = read_f32(platform::rel(0x807C_AFE4usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x3F0) as u32, (this + 0x434) as u32, global_3);
    let result_11 = call1(0x8006_90E0, (this + 0x3D0) as u32);
    result_11
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C1AA0` (`d_basesNP`), 96 bytes.
pub unsafe fn step_through_80064f50_806c1aa0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x134) as usize;
    call1(method_2, this as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C1BB0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c1bb0() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806C1BC0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806c1bc0() -> u32 {
    1
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C1BD0` (`d_basesNP`), 240 bytes.
pub unsafe fn step_through_80064af0_806c1bd0(this: usize) -> u32 {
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
    call2(0x8016_A170, (this + 0x3F0) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x3F0) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x3F0) as u32, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x138) as usize;
    let result_9 = call1(method, this as u32);
    result_9
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C1FA0` (`d_basesNP`), 188 bytes.
pub unsafe fn step_through_806c2140_806c1fa0(this: usize, arg4: usize) -> u32 {
    let object_4 = read_u32(arg4 + 4) as usize;
    let object_4_2 = read_u32(this + 4) as usize;
    let field_38c = u32::from(read_u8(object_4 + 0x38C));
    let chosen: u32;
    if field_38c.wrapping_add(0xFF) & 0xFF <= 1 {
        let field_a1 = u32::from(read_u8(this + 0xA1));
        write_u8(this + 0xA1, (field_a1 | 2) as u8);
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method = read_u32(object_60 + 0x3F4) as usize;
        call4(method, object_4 as u32, object_4_2 as u32, 0, object_4 as u32);
        let object_60_2 = read_u32(object_4_2 + 0x60) as usize;
        let method_2 = read_u32(object_60_2 + 0x150) as usize;
        call1(method_2, object_4_2 as u32);
        let object_60_3 = read_u32(object_4_2 + 0x60) as usize;
        let method_3 = read_u32(object_60_3 + 0x12C) as usize;
        let result_3 = call1(method_3, object_4_2 as u32);
        chosen = result_3;
    } else {
        let chosen_2: u32;
        if field_38c != 3 {
            let field_2d = u32::from(read_u8(arg4 + 0x2D));
            let chosen_3: u32;
            if field_2d == 2 {
                let field_a1_2 = u32::from(read_u8(this + 0xA1));
                write_u8(this + 0xA1, (field_a1_2 | 2) as u8);
                let result_4 = call4(platform::rel(0x806C_2140usize), object_4_2 as u32, arg4 as u32, field_38c, object_4 as u32);
                chosen_3 = result_4;
            } else {
                chosen_3 = this as u32;
            }
            chosen_2 = chosen_3;
        } else {
            chosen_2 = this as u32;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Calls `0x80162590`.
///
/// # Original (untabled)
/// - Address: `0x806C2060` (`d_basesNP`), 60 bytes.
pub unsafe fn call_80162590_806c2060(arg3: u32) -> u32 {
    let result = call1(0x8016_2590, arg3);
    if result != 0 {
        let field_390 = u32::from(read_u8(result.wrapping_add(0x390) as usize));
        if field_390 == 0 {
            write_u32(result.wrapping_add(0x780) as usize, 1);
        }
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C20A0` (`d_basesNP`), 148 bytes.
pub unsafe fn step_through_80075270_806c20a0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_AFE8usize));
    write_f32(stack, global);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_38f = u32::from(read_u8(this + 0x38F));
    let method_call = platform::guest_fn!(0x8007_5270, fn(u32, u32, f32, f32) -> u32);
    let result = method_call(field_38f, stack as u32, field_ac, field_b0);
    let chosen: u32;
    if result == 3 {
        let field_ac_2 = read_f32(this + 0xAC);
        let global_2 = read_f32(platform::rel(0x807C_B008usize));
        let local_8 = read_f32(stack);
        write_f32(stack + 4, field_ac_2);
        write_f32(stack + 8, local_8);
        write_f32(stack + 0xC, global_2);
        let method_call = platform::guest_fn!(0x8016_C890, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
        method_call(platform::rel(0x807F_7B4Cu32), 0, (stack + 4) as u32, 0, 0, local_8, field_ac_2);
        chosen = 1;
    } else {
        chosen = 0;
    }
    chosen
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C21E0` (`d_basesNP`), 232 bytes.
pub unsafe fn step_through_8006db30_806c21e0(this: usize) -> u32 {
    let result = call1(0x8006_DB30, (this + 0x1EC) as u32);
    let chosen: u32;
    if result != 0 {
        let field_274 = read_u32(this + 0x274);
        if field_274 & 0x0020_0000 != 0 {
            let result_2 = call2(0x8006_EF40, (this + 0x1EC) as u32, 0);
            let chosen_2: u32;
            if result_2 != 0 {
                let field_274_2 = read_u32(this + 0x274);
                if field_274_2 & 0x0020_0000 != 0 {
                    let result_3 = call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
                    let chosen_3: u32;
                    if result_3 != 0 {
                        let field_274_3 = read_u32(this + 0x274);
                        if field_274_3 & 0x0020_0000 != 0 {
                            return 0;
                        }
                        let object_60 = read_u32(this + 0x60) as usize;
                        let method = read_u32(object_60 + 0x158) as usize;
                        call2(method, this as u32, 2);
                        chosen_3 = 1;
                    } else {
                        chosen_3 = 0;
                    }
                    return chosen_3;
                }
                let object_60_2 = read_u32(this + 0x60) as usize;
                let method_2 = read_u32(object_60_2 + 0x158) as usize;
                call2(method_2, this as u32, 1);
                chosen_2 = 1;
            } else {
                let result_6 = call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
                let chosen_4: u32;
                if result_6 != 0 {
                    let field_274_4 = read_u32(this + 0x274);
                    if field_274_4 & 0x0020_0000 != 0 {
                        return 0;
                    }
                    let object_60_3 = read_u32(this + 0x60) as usize;
                    let method_3 = read_u32(object_60_3 + 0x158) as usize;
                    call2(method_3, this as u32, 2);
                    chosen_4 = 1;
                } else {
                    chosen_4 = 0;
                }
                chosen_2 = chosen_4;
            }
            return chosen_2;
        }
        let object_60_4 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60_4 + 0x158) as usize;
        call2(method_4, this as u32, 0);
        chosen = 1;
    } else {
        let result_9 = call2(0x8006_EF40, (this + 0x1EC) as u32, 0);
        let chosen_5: u32;
        if result_9 != 0 {
            let field_274_5 = read_u32(this + 0x274);
            if field_274_5 & 0x0020_0000 != 0 {
                let result_10 = call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
                let chosen_6: u32;
                if result_10 != 0 {
                    let field_274_6 = read_u32(this + 0x274);
                    if field_274_6 & 0x0020_0000 != 0 {
                        return 0;
                    }
                    let object_60_5 = read_u32(this + 0x60) as usize;
                    let method_5 = read_u32(object_60_5 + 0x158) as usize;
                    call2(method_5, this as u32, 2);
                    chosen_6 = 1;
                } else {
                    chosen_6 = 0;
                }
                return chosen_6;
            }
            let object_60_6 = read_u32(this + 0x60) as usize;
            let method_6 = read_u32(object_60_6 + 0x158) as usize;
            call2(method_6, this as u32, 1);
            chosen_5 = 1;
        } else {
            let result_13 = call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
            let chosen_7: u32;
            if result_13 != 0 {
                let field_274_7 = read_u32(this + 0x274);
                if field_274_7 & 0x0020_0000 != 0 {
                    return 0;
                }
                let object_60_7 = read_u32(this + 0x60) as usize;
                let method_7 = read_u32(object_60_7 + 0x158) as usize;
                call2(method_7, this as u32, 2);
                chosen_7 = 1;
            } else {
                chosen_7 = 0;
            }
            chosen_5 = chosen_7;
        }
        chosen = chosen_5;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C22D0` (`d_basesNP`), 204 bytes.
pub unsafe fn step_through_8016c890_806c22d0(this: usize, arg4: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let chosen: u32;
    if arg4 <= 2 {
        let field_b4 = read_f32(this + 0xB4);
        let field_b0 = read_f32(this + 0xB0);
        let field_ac = read_f32(this + 0xAC);
        write_f32(stack + 8, field_ac);
        write_f32(stack + 0xC, field_b0);
        write_f32(stack + 0x10, field_b4);
        write_u16(stack, 0);
        write_u16(stack + 2, 0);
        write_u16(stack + 4, 0);
        let chosen_2: f32;
        if arg4 == 2 {
            let field_e8 = read_f32(this + 0xE8);
            let global = read_f32(platform::rel(0x807C_AFE8usize));
            if field_e8 >= global {
                write_u16(stack + 4, 0x4000);
                let field_484 = read_u32(this + 0x484);
                let field_7f808410 = read_u32(((field_484 << 2).wrapping_add(platform::rel(0x807F_7BF0u32))) as usize);
                let method_call = platform::guest_fn!(0x8016_C890, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
                let result = method_call(field_7f808410, 0, (stack + 8) as u32, stack as u32, 0, field_e8, field_ac);
                return result;
            }
            write_u16(stack + 4, 0xC000);
            chosen_2 = field_e8;
        } else {
            if arg4 == 1 {
                write_u16(stack + 4, 0x8000);
            } else {
                if arg4 == 0 {
                    write_u16(stack + 4, 0);
                }
            }
            chosen_2 = field_b0;
        }
        let field_484_2 = read_u32(this + 0x484);
        let field_7f808410_2 = read_u32(((field_484_2 << 2).wrapping_add(platform::rel(0x807F_7BF0u32))) as usize);
        let method_call = platform::guest_fn!(0x8016_C890, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
        let result_2 = method_call(field_7f808410_2, 0, (stack + 8) as u32, stack as u32, 0, chosen_2, field_ac);
        chosen = result_2;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Calls the virtual method in slot `+0xA0`.
///
/// # Original (untabled)
/// - Address: `0x806C23A0` (`d_basesNP`), 56 bytes.
pub unsafe fn call_slot_a0_806c23a0(this: usize) -> u32 {
    let object_5b0 = read_u32(this + 0x5B0) as usize;
    let field_484 = read_u32(this + 0x484);
    let method = read_u32(object_5b0 + 0xA0) as usize;
    let field_7f808398 = read_u32(((field_484 << 2).wrapping_add(platform::rel(0x807F_7C68u32))) as usize);
    let result = call6(method, (this + 0x5B0) as u32, field_7f808398, 0, (this + 0x474) as u32, 0, (this + 0xDC) as u32);
    result
}

/// Calls the virtual method in slot `+0xA0`.
///
/// # Original (untabled)
/// - Address: `0x806C23E0` (`d_basesNP`), 56 bytes.
pub unsafe fn call_slot_a0_806c23e0(this: usize) -> u32 {
    let object_488 = read_u32(this + 0x488) as usize;
    let field_484 = read_u32(this + 0x484);
    let method = read_u32(object_488 + 0xA0) as usize;
    let field_7f80830c = read_u32(((field_484 << 2).wrapping_add(platform::rel(0x807F_7CF4u32))) as usize);
    let result = call6(method, (this + 0x488) as u32, field_7f80830c, 0, (this + 0xAC) as u32, 0, 0);
    result
}

/// Calls `0x8016C890`.
///
/// # Original (untabled)
/// - Address: `0x806C2420` (`d_basesNP`), 44 bytes.
pub unsafe fn call_8016c890_806c2420(this: usize) -> u32 {
    let field_484 = read_u32(this + 0x484);
    let field_7f80828c = read_u32(((field_484 << 2).wrapping_add(platform::rel(0x807F_7D74u32))) as usize);
    let result = call5(0x8016_C890, field_7f80828c, 0, (this + 0xAC) as u32, 0, 0);
    result
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x806C2450` (`d_basesNP`), 24 bytes.
pub unsafe fn copy_into_e8_806c2450(this: usize) {
    let global = read_f32(platform::rel(0x807C_AFE8usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C2470` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c2470() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C2480` (`d_basesNP`), 176 bytes.
pub unsafe fn step_through_80162590_806c2480(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x140) as usize;
    call1(method, this as u32);
    let result_2 = call1(0x8016_2590, this as u32);
    if result_2 != 0 {
        let field_390 = u32::from(read_u8(result_2.wrapping_add(0x390) as usize));
        if field_390 == 0 {
            let field_460 = read_u32(this + 0x460);
            let chosen: u32;
            if field_460 != 0 {
                let object_394 = read_u32(this + 0x394) as usize;
                let method_2 = read_u32(object_394 + 0x18) as usize;
                call2(method_2, (this + 0x394) as u32, platform::rel(0x8082_CB44u32));
                let object_60_2 = read_u32(this + 0x60) as usize;
                let method_3 = read_u32(object_60_2 + 0x134) as usize;
                call1(method_3, this as u32);
                let object_394_2 = read_u32(this + 0x394) as usize;
                let method_4 = read_u32(object_394_2 + 0x1C) as usize;
                let result_5 = call1(method_4, (this + 0x394) as u32);
                chosen = result_5;
            } else {
                chosen = result_2;
            }
            return chosen;
        }
    }
    let result_6 = call1(0x8016_2510, this as u32);
    result_6
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C25B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c25b0() {
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C25C0` (`d_basesNP`), 184 bytes.
pub unsafe fn step_through_8006cd40_806c25c0(this: usize) -> u32 {
    let object_434 = read_u32(this + 0x434) as usize;
    let method = read_u32(object_434 + 0x14) as usize;
    call1(method, (this + 0x434) as u32);
    call1(0x8006_CD40, this as u32);
    let field_480 = read_u32(this + 0x480);
    if (field_480 as i32) > 0 {
        write_u32(this + 0x480, field_480.wrapping_sub(1));
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0x140) as usize;
        call1(method_2, this as u32);
    }
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_2 + 0x13C) as usize;
    call1(method_3, this as u32);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_4 = read_u32(object_60_3 + 0x154) as usize;
    let result_5 = call1(method_4, this as u32);
    let chosen: u32;
    if result_5 != 0 {
        let object_60_4 = read_u32(this + 0x60) as usize;
        let method_5 = read_u32(object_60_4 + 0x164) as usize;
        call1(method_5, this as u32);
        let result_7 = call1(0x8016_2510, this as u32);
        chosen = result_7;
    } else {
        chosen = result_5;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C2680` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8008c330_806c2680(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x148) as usize;
    call1(method, this as u32);
    call1(0x8008_C330, (this + 0x148) as u32);
    let global = read_f32(platform::rel(0x807C_B00Cusize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_u32(this + 0x480, 0x10);
    let global_2 = read_u32(0x8042_9D60);
    call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
    let result_4 = call4(0x8019_8C30, global_2, 0x51D, stack as u32, 0);
    result_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C2710` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c2710() {
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C2720` (`d_basesNP`), 332 bytes.
pub unsafe fn step_through_8006cd40_806c2720(this: usize) -> u32 {
    let object_434 = read_u32(this + 0x434) as usize;
    let method = read_u32(object_434 + 0x14) as usize;
    call1(method, (this + 0x434) as u32);
    call1(0x8006_CD40, this as u32);
    let field_dc = read_f32(this + 0xDC);
    let global = read_f32(platform::rel(0x807C_B010usize));
    let field_e0 = read_f32(this + 0xE0);
    let field_e4 = read_f32(this + 0xE4);
    let global_2 = read_f32(platform::rel(0x807C_B014usize));
    write_f32(this + 0xDC, fadds(f64::from(field_dc), f64::from(global)));
    write_f32(this + 0xE0, fadds(f64::from(field_e0), f64::from(global)));
    write_f32(this + 0xE4, fadds(f64::from(field_e4), f64::from(global)));
    if fadds(f64::from(field_dc), f64::from(global)) > global_2 {
        write_f32(this + 0xDC, global_2);
        write_f32(this + 0xE0, global_2);
        write_f32(this + 0xE4, global_2);
    }
    let field_480 = read_u32(this + 0x480);
    if (field_480 as i32) > 0 {
        write_u32(this + 0x480, field_480.wrapping_sub(1));
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0x140) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32, f32, f32, f32, f32) -> u32);
        method_call(this as u32, fadds(f64::from(field_e4), f64::from(global)), fadds(f64::from(field_e0), f64::from(global)), fadds(f64::from(field_dc), f64::from(global)), global);
    }
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_2 + 0x13C) as usize;
    call1(method_3, this as u32);
    let global_3 = read_f32(platform::rel(0x807C_B018usize));
    let field_e0_2 = read_f32(this + 0xE0);
    let field_dc_2 = read_f32(this + 0xDC);
    write_f32(this + 0x170, (f64::from(global_3) * f64::from(field_e0_2)) as f32);
    write_f32(this + 0x16C, (f64::from(global_3) * f64::from(field_dc_2)) as f32);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_4 = read_u32(object_60_3 + 0x15C) as usize;
    let method_call = platform::guest_fn!(method_4, fn(u32, f32, f32) -> u32);
    let result_5 = method_call(this as u32, (f64::from(global_3) * f64::from(field_e0_2)) as f32, global_3);
    let chosen: u32;
    if result_5 != 0 {
        let result_6 = call1(0x8016_2510, this as u32);
        chosen = result_6;
    } else {
        let object_60_4 = read_u32(this + 0x60) as usize;
        let method_5 = read_u32(object_60_4 + 0x154) as usize;
        let result_7 = call1(method_5, this as u32);
        let chosen_2: u32;
        if result_7 != 0 {
            let object_60_5 = read_u32(this + 0x60) as usize;
            let method_6 = read_u32(object_60_5 + 0x164) as usize;
            call1(method_6, this as u32);
            let result_9 = call1(0x8016_2510, this as u32);
            chosen_2 = result_9;
        } else {
            chosen_2 = result_7;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C2870` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_80162510_806c2870(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x144) as usize;
    call1(method, this as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0x164) as usize;
    call1(method_2, this as u32);
    let result_3 = call1(0x8016_2510, this as u32);
    result_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C28D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c28d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C28E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c28e0() {
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C28F0` (`d_basesNP`), 888 bytes.
pub unsafe fn step_through_806c17e0_806c28f0() -> u32 {
    // The original's frame of 0xc0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 46]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_7EF0usize));
    let global_2 = read_u32(platform::rel(0x807F_7EF4usize));
    let global_3 = read_u32(platform::rel(0x807F_7EF8usize));
    let global_4 = read_u32(platform::rel(0x807F_7EFCusize));
    let global_5 = read_u32(platform::rel(0x807F_7F00usize));
    let global_6 = read_u32(platform::rel(0x807F_7F04usize));
    let global_7 = read_u32(platform::rel(0x807F_7F08usize));
    let global_8 = read_u32(platform::rel(0x807F_7F0Cusize));
    let global_9 = read_u32(platform::rel(0x807F_7F10usize));
    write_u32(stack + 0x6C, global);
    write_u32(stack + 0x70, global_2);
    write_u32(stack + 0x74, global_3);
    write_u32(stack + 0x78, global_4);
    write_u32(stack + 0x7C, global_5);
    write_u32(stack + 0x80, global_6);
    write_u32(stack + 0x84, global_7);
    write_u32(stack + 0x88, global_8);
    write_u32(stack + 0x8C, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x806C_17E0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x807F_7F08u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x8082_CB04u32), platform::rel(0x807F_7F80u32));
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_CB10usize), local_8c);
    write_u32(platform::rel(0x8082_CB14usize), local_90);
    write_u32(platform::rel(0x8082_CB18usize), local_94);
    write_u32(platform::rel(0x8082_CB1Cusize), local_80);
    write_u32(platform::rel(0x8082_CB20usize), local_84);
    write_u32(platform::rel(0x8082_CB24usize), local_88);
    write_u32(platform::rel(0x8082_CB28usize), local_74);
    write_u32(platform::rel(0x8082_CB2Cusize), local_78);
    write_u32(platform::rel(0x8082_CB30usize), local_7c);
    write_u32(platform::rel(0x8082_CB04usize), platform::rel(0x807F_7FF8u32));
    write_u32(platform::rel(0x8082_CB34usize), result);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_CB04u32), platform::rel(0x806C_2CD0u32), platform::rel(0x8082_CAF8u32), local_78, local_74, local_88, local_84, local_80);
    let global_10 = read_u32(platform::rel(0x807F_7F14usize));
    let global_11 = read_u32(platform::rel(0x807F_7F18usize));
    let global_12 = read_u32(platform::rel(0x807F_7F1Cusize));
    let global_13 = read_u32(platform::rel(0x807F_7F20usize));
    let global_14 = read_u32(platform::rel(0x807F_7F24usize));
    let global_15 = read_u32(platform::rel(0x807F_7F28usize));
    let global_16 = read_u32(platform::rel(0x807F_7F2Cusize));
    let global_17 = read_u32(platform::rel(0x807F_7F30usize));
    let global_18 = read_u32(platform::rel(0x807F_7F34usize));
    write_u32(stack + 0x48, global_10);
    write_u32(stack + 0x4C, global_11);
    write_u32(stack + 0x50, global_12);
    write_u32(stack + 0x54, global_13);
    write_u32(stack + 0x58, global_14);
    write_u32(stack + 0x5C, global_15);
    write_u32(stack + 0x60, global_16);
    write_u32(stack + 0x64, global_17);
    write_u32(stack + 0x68, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x806C_17F0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x807F_7F2Cu32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x8082_CB44u32), platform::rel(0x807F_7F9Cu32));
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_CB50usize), local_68);
    write_u32(platform::rel(0x8082_CB54usize), local_6c);
    write_u32(platform::rel(0x8082_CB58usize), local_70);
    write_u32(platform::rel(0x8082_CB5Cusize), local_5c);
    write_u32(platform::rel(0x8082_CB60usize), local_60);
    write_u32(platform::rel(0x8082_CB64usize), local_64);
    write_u32(platform::rel(0x8082_CB68usize), local_50);
    write_u32(platform::rel(0x8082_CB6Cusize), local_54);
    write_u32(platform::rel(0x8082_CB70usize), local_58);
    write_u32(platform::rel(0x8082_CB44usize), platform::rel(0x807F_7FF8u32));
    write_u32(platform::rel(0x8082_CB74usize), result_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_CB44u32), platform::rel(0x806C_2CD0u32), platform::rel(0x8082_CB38u32), local_54, local_50, local_64, local_60, local_5c);
    let global_19 = read_u32(platform::rel(0x807F_7F38usize));
    let global_20 = read_u32(platform::rel(0x807F_7F3Cusize));
    let global_21 = read_u32(platform::rel(0x807F_7F40usize));
    let global_22 = read_u32(platform::rel(0x807F_7F44usize));
    let global_23 = read_u32(platform::rel(0x807F_7F48usize));
    let global_24 = read_u32(platform::rel(0x807F_7F4Cusize));
    let global_25 = read_u32(platform::rel(0x807F_7F50usize));
    let global_26 = read_u32(platform::rel(0x807F_7F54usize));
    let global_27 = read_u32(platform::rel(0x807F_7F58usize));
    write_u32(stack + 0x24, global_19);
    write_u32(stack + 0x28, global_20);
    write_u32(stack + 0x2C, global_21);
    write_u32(stack + 0x30, global_22);
    write_u32(stack + 0x34, global_23);
    write_u32(stack + 0x38, global_24);
    write_u32(stack + 0x3C, global_25);
    write_u32(stack + 0x40, global_26);
    write_u32(stack + 0x44, global_27);
    let method_call = platform::guest_fn!(platform::rel(0x806C_1800usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_7 = method_call(platform::rel(0x807F_7F50u32), global_26, global_25, global_24, global_23, global_22, global_21, global_20);
    call2(0x8015_F7C0, platform::rel(0x8082_CB84u32), platform::rel(0x807F_7FB8u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_CB90usize), local_44);
    write_u32(platform::rel(0x8082_CB94usize), local_48);
    write_u32(platform::rel(0x8082_CB98usize), local_4c);
    write_u32(platform::rel(0x8082_CB9Cusize), local_38);
    write_u32(platform::rel(0x8082_CBA0usize), local_3c);
    write_u32(platform::rel(0x8082_CBA4usize), local_40);
    write_u32(platform::rel(0x8082_CBA8usize), local_2c);
    write_u32(platform::rel(0x8082_CBACusize), local_30);
    write_u32(platform::rel(0x8082_CBB0usize), local_34);
    write_u32(platform::rel(0x8082_CB84usize), platform::rel(0x807F_7FF8u32));
    write_u32(platform::rel(0x8082_CBB4usize), result_7);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_CB84u32), platform::rel(0x806C_2CD0u32), platform::rel(0x8082_CB78u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_28 = read_u32(platform::rel(0x807F_7F5Cusize));
    let global_29 = read_u32(platform::rel(0x807F_7F60usize));
    let global_30 = read_u32(platform::rel(0x807F_7F64usize));
    let global_31 = read_u32(platform::rel(0x807F_7F68usize));
    let global_32 = read_u32(platform::rel(0x807F_7F6Cusize));
    let global_33 = read_u32(platform::rel(0x807F_7F70usize));
    let global_34 = read_u32(platform::rel(0x807F_7F74usize));
    let global_35 = read_u32(platform::rel(0x807F_7F78usize));
    let global_36 = read_u32(platform::rel(0x807F_7F7Cusize));
    write_u32(stack, global_28);
    write_u32(stack + 4, global_29);
    write_u32(stack + 8, global_30);
    write_u32(stack + 0xC, global_31);
    write_u32(stack + 0x10, global_32);
    write_u32(stack + 0x14, global_33);
    write_u32(stack + 0x18, global_34);
    write_u32(stack + 0x1C, global_35);
    write_u32(stack + 0x20, global_36);
    let method_call = platform::guest_fn!(platform::rel(0x806C_1810usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_10 = method_call(platform::rel(0x807F_7F74u32), global_35, global_34, global_33, global_32, global_31, global_30, global_29);
    call2(0x8015_F7C0, platform::rel(0x8082_CBC4u32), platform::rel(0x807F_7FDCu32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_CBD0usize), local_20);
    write_u32(platform::rel(0x8082_CBD4usize), local_24);
    write_u32(platform::rel(0x8082_CBD8usize), local_28);
    write_u32(platform::rel(0x8082_CBDCusize), local_14);
    write_u32(platform::rel(0x8082_CBE0usize), local_18);
    write_u32(platform::rel(0x8082_CBE4usize), local_1c);
    write_u32(platform::rel(0x8082_CBE8usize), local_8);
    write_u32(platform::rel(0x8082_CBECusize), local_c);
    write_u32(platform::rel(0x8082_CBF0usize), local_10);
    write_u32(platform::rel(0x8082_CBC4usize), platform::rel(0x807F_7FF8u32));
    write_u32(platform::rel(0x8082_CBF4usize), result_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_12 = method_call(platform::rel(0x8082_CBC4u32), platform::rel(0x806C_2CD0u32), platform::rel(0x8082_CBB8u32), local_c, local_8, local_1c, local_18, local_14);
    result_12
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806C2C70` (`d_basesNP`), 88 bytes.
pub unsafe fn destroy_806c2c70(arg3: u32, arg4: u32) {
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
/// - Address: `0x806C2D30` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_806c2e10_806c2d30(this: usize) -> u32 {
    let object_30 = read_u32(this + 0x30) as usize;
    let vtable = read_u32(object_30) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, object_30 as u32);
    let chosen: u32;
    if result == 0 {
        let object_30_2 = read_u32(this + 0x30) as usize;
        let object_30_3 = read_u32(object_30_2 + 0x30) as usize;
        let vtable_2 = read_u32(object_30_3) as usize;
        let method_2 = read_u32(vtable_2 + 0xC) as usize;
        let result_2 = call1(method_2, object_30_3 as u32);
        let chosen_2: u32;
        if result_2 == 0 {
            let object_30_4 = read_u32(object_30_2 + 0x30) as usize;
            let object_30_5 = read_u32(object_30_4 + 0x30) as usize;
            let vtable_3 = read_u32(object_30_5) as usize;
            let method_3 = read_u32(vtable_3 + 0xC) as usize;
            let result_3 = call1(method_3, object_30_5 as u32);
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
                    let method_5 = read_u32(vtable_5 + 0xC) as usize;
                    let result_5 = call1(method_5, object_30_9 as u32);
                    let chosen_5: u32;
                    if result_5 != 0 {
                        chosen_5 = object_30_8 as u32;
                    } else {
                        let field_30 = read_u32(object_30_8 + 0x30);
                        let result_6 = call1(platform::rel(0x806C_2E10usize), field_30);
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
/// - Address: `0x806C2F80` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806c2f80(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Writes fixed values, starting at `+0x70`.
///
/// # Original (untabled)
/// - Address: `0x806C3060` (`d_basesNP`), 44 bytes.
pub unsafe fn reset_70_806c3060(this: usize) -> u32 {
    write_u32(this + 0x70, 0);
    write_u8(this + 0x80, 0);
    write_u32(this + 0x74, 0);
    write_u8(this + 0x81, 0);
    write_u32(this + 0x78, 0);
    write_u8(this + 0x82, 0);
    write_u32(this + 0x7C, 0);
    write_u8(this + 0x83, 0);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806C3090` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806c3090() -> u32 {
    1
}

/// Calls `0x80092480`.
///
/// # Original (untabled)
/// - Address: `0x806C3530` (`d_basesNP`), 44 bytes.
pub unsafe fn call_80092480_806c3530() -> u32 {
    let global = read_u32(0x8042_9EE8);
    call1(0x8009_2480, global);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C3560` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_8006c490_806c3560(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8006_C490, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x806C35C0` (`d_basesNP`), 328 bytes.
pub unsafe fn create_806c35c0() -> u32 {
    let result = call1(0x8016_28C0, 0x8A0);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807F_5880u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x807F_5880u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
        call1(0x8016_8D10, result.wrapping_add(0x584));
        write_u32(result.wrapping_add(0x584) as usize, platform::rel(0x807E_3E98u32));
        call2(0x8007_F7A0, result.wrapping_add(0x5E0), platform::rel(0x807E_3E98u32));
        write_u32(result.wrapping_add(0x6CC) as usize, 0);
        write_u32(result.wrapping_add(0x6D0) as usize, 0);
        call1(0x800E_8130, result.wrapping_add(0x6DC));
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807F_8200u32));
        call1(0x802D_7AA0, result.wrapping_add(0x6FC));
        write_u32(result.wrapping_add(0x810) as usize, 0);
        write_u32(result.wrapping_add(0x814) as usize, 0);
        write_u8(result.wrapping_add(0x818) as usize, 0);
        write_u8(result.wrapping_add(0x819) as usize, 0);
        write_u32(result.wrapping_add(0x81C) as usize, 0);
        write_u32(result.wrapping_add(0x820) as usize, 0);
        write_u32(result.wrapping_add(0x6FC) as usize, 0x8031_0ED8);
        write_u32(result.wrapping_add(0x834) as usize, platform::rel(0x807F_8570u32));
        write_u32(result.wrapping_add(0x838) as usize, result);
        write_u32(result.wrapping_add(0x83C) as usize, 0);
        write_u32(result.wrapping_add(0x840) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x844) as usize, 0);
        write_u32(result.wrapping_add(0x848) as usize, 0);
        call4(0x8016_A5E0, result.wrapping_add(0x84C), 0x8032_95D8, platform::rel(0x807F_8570u32), 0x8031_0ED8);
        write_u32(result.wrapping_add(0x840) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x868) as usize, 0);
        write_u32(result.wrapping_add(0x870) as usize, 0);
        write_u32(result.wrapping_add(0x874) as usize, 0);
        write_u32(result.wrapping_add(0x878) as usize, 0);
        write_u32(result.wrapping_add(0x87C) as usize, 0);
        write_u32(result.wrapping_add(0x880) as usize, 0);
        write_u32(result.wrapping_add(0x884) as usize, 0);
        write_u32(result.wrapping_add(0x888) as usize, 0);
        write_u32(result.wrapping_add(0x88C) as usize, 0);
        write_u32(result.wrapping_add(0x890) as usize, 0);
        write_u32(result.wrapping_add(0x894) as usize, 0);
    }
    result
}

/// Writes fixed values, starting at `+0x870`.
///
/// # Original (untabled)
/// - Address: `0x806C3AC0` (`d_basesNP`), 84 bytes.
pub unsafe fn reset_870_806c3ac0(this: usize) {
    write_u32(this + 0x870, platform::rel(0x807F_8150u32));
    write_u32(this + 0x874, platform::rel(0x807F_8158u32));
    write_u32(this + 0x878, platform::rel(0x807F_8168u32));
    write_u32(this + 0x87C, platform::rel(0x807F_8174u32));
    write_u32(this + 0x880, platform::rel(0x807F_8180u32));
    write_u32(this + 0x884, platform::rel(0x807F_8190u32));
    write_u32(this + 0x888, platform::rel(0x807F_81A4u32));
    write_u32(this + 0x88C, platform::rel(0x807F_81B4u32));
    write_u32(this + 0x890, platform::rel(0x807F_81C8u32));
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C3B20` (`d_basesNP`), 284 bytes.
pub unsafe fn step_through_80168400_806c3b20(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call1(0x8016_8400, (this + 0x544) as u32);
    write_u32(stack, result);
    let result_2 = call2(0x8023_B200, stack as u32, platform::rel(0x807F_8168u32));
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2F8) as usize;
    call1(method, this as u32);
    let chosen: u32;
    if result_2 != 0 {
        let field_c = read_u32(result_2.wrapping_add(0xC) as usize);
        chosen = field_c;
    } else {
        chosen = 0;
    }
    call3(0x8016_8230, (this + 0x544) as u32, chosen, (stack + 0x10) as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0x2B0) as usize;
    let method_call = platform::guest_fn!(method_2, fn(u32) -> f32);
    let result_5 = method_call(this as u32);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_3 + 0x2B0) as usize;
    let method_call = platform::guest_fn!(method_3, fn(u32) -> f32);
    let result_6 = method_call(this as u32);
    let object_60_4 = read_u32(this + 0x60) as usize;
    let method_4 = read_u32(object_60_4 + 0x2B0) as usize;
    let method_call = platform::guest_fn!(method_4, fn(u32) -> f32);
    let result_7 = method_call(this as u32);
    let global = read_f32(platform::rel(0x807C_B044usize));
    write_f32(stack + 4, result_7);
    write_f32(stack + 8, result_6);
    write_f32(stack + 0xC, result_5);
    write_f32(stack + 0x18, global);
    let result_8 = call5(0x8016_C890, platform::rel(0x807F_81D8u32), 0, (stack + 0x10) as u32, 0, (stack + 4) as u32);
    result_8
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806C3C40` (`d_basesNP`), 12 bytes.
pub unsafe fn get_0_806c3c40() -> f32 {
    let global = read_f32(platform::rel(0x807C_B048usize));
    global
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C3C50` (`d_basesNP`), 328 bytes.
pub unsafe fn step_through_800690c0_806c3c50(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8037_7C48);
    call5(0x8006_90C0, (this + 0x524) as u32, 0xFFFF_FFFF, global, 0, 0x20);
    let field_870 = read_u32(this + 0x870);
    let global_2 = read_u32(0x8042_A038);
    let field_874 = read_u32(this + 0x874);
    let result_2 = call3(0x800D_F180, global_2.wrapping_add(4), field_870, field_874);
    write_u32(this + 0x540, result_2);
    let field_878 = read_u32(this + 0x878);
    let result_3 = call2(0x8023_9E30, (this + 0x540) as u32, field_878);
    write_u32(stack + 0x14, result_3);
    call6(0x8016_9D90, (this + 0x544) as u32, (stack + 0x14) as u32, (this + 0x524) as u32, 0x120, 1, 0);
    call1(0x8006_4C00, (this + 0x544) as u32);
    let field_87c = read_u32(this + 0x87C);
    let result_6 = call2(0x8023_A0B0, (this + 0x540) as u32, field_87c);
    write_u32(stack + 0xC, result_6);
    write_u32(stack + 0x10, result_3);
    call5(0x8016_50D0, (this + 0x584) as u32, (stack + 0x10) as u32, (stack + 0xC) as u32, (this + 0x524) as u32, 0);
    let field_894 = read_u32(this + 0x894);
    if field_894 != 0 {
        let result_8 = call2(0x8023_A270, (this + 0x540) as u32, field_894);
        write_u32(this + 0x83C, result_8);
        write_u32(stack + 4, result_8);
        write_u32(stack + 8, result_3);
        call6(0x8016_7420, (this + 0x840) as u32, (stack + 8) as u32, (stack + 4) as u32, (this + 0x524) as u32, 0, 1);
        let field_83c = read_u32(this + 0x83C);
        write_u32(stack, field_83c);
        call5(0x8016_7800, (this + 0x840) as u32, (this + 0x544) as u32, stack as u32, 0, 0);
        let object_544 = read_u32(this + 0x544) as usize;
        let method = read_u32(object_544 + 0x18) as usize;
        call2(method, (this + 0x544) as u32, (this + 0x840) as u32);
    }
    let result_12 = call1(0x8006_90E0, (this + 0x524) as u32);
    result_12
}

/// Computes a result from memory.
///
/// # Original (untabled)
/// - Address: `0x806C3ED0` (`d_basesNP`), 20 bytes.
pub unsafe fn query_0_806c3ed0(this: usize) -> f32 {
    let field_6c8 = read_f32(this + 0x6C8);
    let global = read_f32(platform::rel(0x807C_B030usize));
    (f64::from(field_6c8) * f64::from(global)) as f32
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806C3EF0` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_806c3ef0() -> f32 {
    let global = read_f32(platform::rel(0x807C_B034usize));
    global
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C3F80` (`d_basesNP`), 336 bytes.
pub unsafe fn step_through_80064af0_806c3f80(this: usize) -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2FC) as usize;
    call1(method, this as u32);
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
    let field_dc = read_f32(this + 0xDC);
    let field_e0 = read_f32(this + 0xE0);
    let field_e4 = read_f32(this + 0xE4);
    let method_call = platform::guest_fn!(0x801C_0C60, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x20) as u32, field_dc, field_e0, field_e4);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x20) as u32, (this + 0x7C) as u32);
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
    call2(0x8016_A1A0, (this + 0x544) as u32, 0);
    call3(0x8016_8180, (this + 0x544) as u32, 0, (stack + 0x50) as u32);
    let result_12 = call2(0x8016_F130, (stack + 0x50) as u32, (this + 0x828) as u32);
    let field_828 = read_f32(this + 0x828);
    let field_ac_2 = read_f32(this + 0xAC);
    let field_82c = read_f32(this + 0x82C);
    let field_b0_2 = read_f32(this + 0xB0);
    let field_830 = read_f32(this + 0x830);
    let field_b4_2 = read_f32(this + 0xB4);
    write_f32(this + 0x828, fsubs(f64::from(field_828), f64::from(field_ac_2)));
    write_f32(this + 0x82C, fsubs(f64::from(field_82c), f64::from(field_b0_2)));
    write_f32(this + 0x830, fsubs(f64::from(field_830), f64::from(field_b4_2)));
    result_12
}

/// Calls `0x80162590`.
///
/// # Original (untabled)
/// - Address: `0x806C4140` (`d_basesNP`), 116 bytes.
pub unsafe fn call_80162590_806c4140(this: usize) -> u32 {
    let result = call1(0x8016_2590, this as u32);
    if result != 0 {
        let field_ac = read_f32(result.wrapping_add(0xAC) as usize);
        let field_ac_2 = read_f32(this + 0xAC);
        let field_348 = u32::from(read_u8(this + 0x348));
        write_f32(this + 0x898, fsubs(f64::from(field_ac), f64::from(field_ac_2)));
        let field_ac_3 = read_f32(result.wrapping_add(0xAC) as usize);
        write_f32(this + 0xAC, field_ac_3);
        write_u32(this + 0x86C, field_348);
        let field_348_2 = u32::from(read_u8(result.wrapping_add(0x348) as usize));
        write_u8(this + 0x348, field_348_2 as u8);
        let field_100 = read_u16(result.wrapping_add(0x100) as usize) as i16 as u32;
        write_u16(this + 0x100, field_100 as u16);
        let field_102 = read_u16(result.wrapping_add(0x102) as usize) as i16 as u32;
        write_u16(this + 0x102, field_102 as u16);
        let field_104 = read_u16(result.wrapping_add(0x104) as usize) as i16 as u32;
        write_u16(this + 0x104, field_104 as u16);
    }
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C41C0` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_80162590_806c41c0(this: usize) -> u32 {
    let result = call1(0x8016_2590, this as u32);
    if result != 0 {
        let method_call = platform::guest_fn!(0x8016_80C0, fn(u32) -> f32);
        let result_2 = method_call(result.wrapping_add(0x644));
        let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
        method_call((this + 0x584) as u32, result_2);
    }
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    let result_4 = call1(method, (this + 0x544) as u32);
    result_4
}

/// Writes fixed values, starting at `+0x6F8`.
///
/// # Original (untabled)
/// - Address: `0x806C4220` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_6f8_806c4220(this: usize) {
    write_u32(this + 0x6F8, 1);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C4230` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c4230() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C4240` (`d_basesNP`), 100 bytes.
pub unsafe fn step_through_8006cde0_806c4240(this: usize) {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x360) as usize;
    call1(method, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_4 != 0 {
        let global = read_f32(platform::rel(0x807C_B028usize));
        write_f32(this + 0xEC, global);
    }
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C42B0` (`d_basesNP`), 148 bytes.
pub unsafe fn step_through_8023a0b0_806c42b0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_87c = read_u32(this + 0x87C);
    let result = call2(0x8023_A0B0, (this + 0x540) as u32, field_87c);
    let result_2 = call1(0x8016_2590, this as u32);
    let field_348 = u32::from(read_u8(result_2.wrapping_add(0x348) as usize));
    write_u8(this + 0x348, field_348 as u8);
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, stack as u32, 0);
    let global = read_f32(platform::rel(0x807C_B04Cusize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x544) as u32, (this + 0x584) as u32, global);
    let global_2 = read_f32(platform::rel(0x807C_B050usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    let result_5 = method_call((this + 0x584) as u32, global_2);
    write_u32(this + 0x6F8, 1);
    result_5
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C4350` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c4350() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C4360` (`d_basesNP`), 100 bytes.
pub unsafe fn step_through_8006cde0_806c4360(this: usize) {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x360) as usize;
    call1(method, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_4 != 0 {
        let global = read_f32(platform::rel(0x807C_B028usize));
        write_f32(this + 0xEC, global);
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C4450` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c4450() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C4550` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c4550() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C4650` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c4650() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C4750` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c4750() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C47D0` (`d_basesNP`), 152 bytes.
pub unsafe fn step_through_8023a0b0_806c47d0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_890 = read_u32(this + 0x890);
    let result = call2(0x8023_A0B0, (this + 0x540) as u32, field_890);
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, stack as u32, 1);
    let global = read_f32(platform::rel(0x807C_B04Cusize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x544) as u32, (this + 0x584) as u32, global);
    let global_2 = read_f32(platform::rel(0x807C_B050usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x584) as u32, global_2);
    write_u32(this + 0x6F8, 1);
    write_u32(this + 0x6D0, 0);
    let result_5 = call1(0x8007_F950, (this + 0x5E0) as u32);
    let global_3 = read_f32(platform::rel(0x807C_B028usize));
    write_f32(this + 0x6C8, global_3);
    result_5
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C4870` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c4870() {
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C4880` (`d_basesNP`), 260 bytes.
pub unsafe fn step_through_801690e0_806c4880(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    let global = read_f32(platform::rel(0x807C_B058usize));
    let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
    let result_2 = method_call((this + 0x584) as u32, global);
    let chosen: u32;
    if result_2 != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0x368) as usize;
        call1(method_2, this as u32);
        let global_2 = read_f32(platform::rel(0x807C_B050usize));
        write_f32(this + 0x6C8, global_2);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60_2 + 0x288) as usize;
        let method_call = platform::guest_fn!(method_3, fn(u32) -> f32);
        let result_4 = method_call(this as u32);
        let field_6c4 = read_f32(this + 0x6C4);
        write_f32(this + 0xB0, fadds(f64::from(field_6c4), f64::from(result_4)));
        let object_60_3 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60_3 + 0x2B4) as usize;
        call1(method_4, this as u32);
        let global_3 = read_f32(platform::rel(0x807C_B028usize));
        write_f32(this + 0x6C8, global_3);
        write_u32(this + 0x6D0, 1);
        let result_6 = call1(0x8007_F900, (this + 0x5E0) as u32);
        chosen = result_6;
    } else {
        chosen = result_2;
    }
    let field_6d0 = read_u32(this + 0x6D0);
    let chosen_2: u32;
    if field_6d0 != 0 {
        let global_4 = read_f32(platform::rel(0x807C_B050usize));
        let global_5 = read_f32(platform::rel(0x807C_B038usize));
        let method_call = platform::guest_fn!(0x8015_F470, fn(u32, f32, f32) -> u32);
        method_call((this + 0x6C8) as u32, global_4, global_5);
        let object_60_4 = read_u32(this + 0x60) as usize;
        let method_5 = read_u32(object_60_4 + 0x304) as usize;
        call1(method_5, this as u32);
        let result_9 = call1(platform::rel(0x806B_53F0usize), this as u32);
        chosen_2 = result_9;
    } else {
        chosen_2 = chosen;
    }
    chosen_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C4990` (`d_basesNP`), 80 bytes.
pub unsafe fn step_through_8006a4b0_806c4990(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_9D60);
    call3(0x8006_A4B0, stack as u32, arg3.wrapping_add(0xAC), arg3);
    let result_2 = call4(0x8019_8C30, global, 0x53A, stack as u32, 0);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C4A90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c4a90() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C4B10` (`d_basesNP`), 188 bytes.
pub unsafe fn step_through_8023a0b0_806c4b10(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let object_824 = read_u32(this + 0x824) as usize;
    let field_0 = read_u32(object_824);
    let result = call2(0x8023_A0B0, (this + 0x540) as u32, field_0);
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, stack as u32, 0);
    let method_call = platform::guest_fn!(0x8016_8080, fn(u32) -> f32);
    let result_3 = method_call((this + 0x584) as u32);
    let global = read_f32(platform::rel(0x807C_B070usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x544) as u32, (this + 0x584) as u32, global);
    let global_2 = read_f32(platform::rel(0x807C_B050usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x584) as u32, global_2);
    let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, f32) -> u32);
    let result_6 = method_call((this + 0x584) as u32, result_3);
    let global_3 = read_f32(platform::rel(0x807C_B028usize));
    write_f32(this + 0xE8, global_3);
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_3);
    write_u32(this + 0x6F8, 1);
    result_6
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C4BD0` (`d_basesNP`), 20 bytes.
pub unsafe fn do_nothing_806c4bd0() {
}

/// Calls `0x806C40D0`.
///
/// # Original (untabled)
/// - Address: `0x806C4BE0` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_806c40d0_806c4be0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x806C_40D0usize), arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C4BF0` (`d_basesNP`), 148 bytes.
pub unsafe fn step_through_8023a0b0_806c4bf0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_824 = read_u32(this + 0x824) as usize;
    let field_4 = read_u32(object_824 + 4);
    let result = call2(0x8023_A0B0, (this + 0x540) as u32, field_4);
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, stack as u32, 0);
    let global = read_f32(platform::rel(0x807C_B028usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x544) as u32, (this + 0x584) as u32, global);
    let global_2 = read_f32(platform::rel(0x807C_B050usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    let result_4 = method_call((this + 0x584) as u32, global_2);
    let global_3 = read_f32(platform::rel(0x807C_B028usize));
    write_f32(this + 0xE8, global_3);
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_3);
    write_u32(this + 0x6F8, 1);
    result_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C4C90` (`d_basesNP`), 20 bytes.
pub unsafe fn do_nothing_806c4c90() {
}

/// Calls `0x806C40D0`.
///
/// # Original (untabled)
/// - Address: `0x806C4CA0` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_806c40d0_806c4ca0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x806C_40D0usize), arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C4CB0` (`d_basesNP`), 148 bytes.
pub unsafe fn step_through_8023a0b0_806c4cb0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_824 = read_u32(this + 0x824) as usize;
    let field_8 = read_u32(object_824 + 8);
    let result = call2(0x8023_A0B0, (this + 0x540) as u32, field_8);
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, stack as u32, 0);
    let global = read_f32(platform::rel(0x807C_B028usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x544) as u32, (this + 0x584) as u32, global);
    let global_2 = read_f32(platform::rel(0x807C_B050usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    let result_4 = method_call((this + 0x584) as u32, global_2);
    let global_3 = read_f32(platform::rel(0x807C_B028usize));
    write_f32(this + 0xE8, global_3);
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_3);
    write_u32(this + 0x6F8, 1);
    result_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C4D50` (`d_basesNP`), 20 bytes.
pub unsafe fn do_nothing_806c4d50() {
}

/// Calls `0x806C40D0`.
///
/// # Original (untabled)
/// - Address: `0x806C4D60` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_806c40d0_806c4d60(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x806C_40D0usize), arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C4D70` (`d_basesNP`), 148 bytes.
pub unsafe fn step_through_8023a0b0_806c4d70(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_824 = read_u32(this + 0x824) as usize;
    let field_c = read_u32(object_824 + 0xC);
    let result = call2(0x8023_A0B0, (this + 0x540) as u32, field_c);
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, stack as u32, 0);
    let global = read_f32(platform::rel(0x807C_B070usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x544) as u32, (this + 0x584) as u32, global);
    let global_2 = read_f32(platform::rel(0x807C_B050usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    let result_4 = method_call((this + 0x584) as u32, global_2);
    let global_3 = read_f32(platform::rel(0x807C_B028usize));
    write_f32(this + 0xE8, global_3);
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_3);
    write_u32(this + 0x6F8, 1);
    result_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C4E10` (`d_basesNP`), 20 bytes.
pub unsafe fn do_nothing_806c4e10() {
}

/// Calls `0x806C40D0`.
///
/// # Original (untabled)
/// - Address: `0x806C4E20` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_806c40d0_806c4e20(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x806C_40D0usize), arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C4E30` (`d_basesNP`), 148 bytes.
pub unsafe fn step_through_8023a0b0_806c4e30(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_824 = read_u32(this + 0x824) as usize;
    let field_10 = read_u32(object_824 + 0x10);
    let result = call2(0x8023_A0B0, (this + 0x540) as u32, field_10);
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, stack as u32, 0);
    let global = read_f32(platform::rel(0x807C_B028usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x544) as u32, (this + 0x584) as u32, global);
    let global_2 = read_f32(platform::rel(0x807C_B050usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    let result_4 = method_call((this + 0x584) as u32, global_2);
    let global_3 = read_f32(platform::rel(0x807C_B028usize));
    write_f32(this + 0xE8, global_3);
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_3);
    write_u32(this + 0x6F8, 1);
    result_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C4ED0` (`d_basesNP`), 20 bytes.
pub unsafe fn do_nothing_806c4ed0() {
}

/// Calls `0x806C40D0`.
///
/// # Original (untabled)
/// - Address: `0x806C4EE0` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_806c40d0_806c4ee0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x806C_40D0usize), arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C4EF0` (`d_basesNP`), 116 bytes.
pub unsafe fn step_through_8023b300_806c4ef0(_arg3: u32, _arg4: u32, arg5: u32, arg6: u32) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_B300, arg6, _arg4);
    let field_8 = read_u32(result.wrapping_add(8) as usize);
    let chosen: u32;
    if field_8 != 0 {
        chosen = result.wrapping_add(field_8);
    } else {
        chosen = 0;
    }
    let result_2 = call2(0x802E_1AB4, chosen, platform::rel(0x807F_8168u32));
    let chosen_2: u32;
    if result_2 == 0 {
        call2(0x8024_19A0, arg5, (stack + 0x10) as u32);
        let result_4 = call2(0x8016_F130, (stack + 0x10) as u32, stack as u32);
        chosen_2 = result_4;
    } else {
        chosen_2 = result_2;
    }
    chosen_2
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C5AA0` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_806c5b80_806c5aa0(this: usize) -> u32 {
    let object_30 = read_u32(this + 0x30) as usize;
    let vtable = read_u32(object_30) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, object_30 as u32);
    let chosen: u32;
    if result == 0 {
        let object_30_2 = read_u32(this + 0x30) as usize;
        let object_30_3 = read_u32(object_30_2 + 0x30) as usize;
        let vtable_2 = read_u32(object_30_3) as usize;
        let method_2 = read_u32(vtable_2 + 0xC) as usize;
        let result_2 = call1(method_2, object_30_3 as u32);
        let chosen_2: u32;
        if result_2 == 0 {
            let object_30_4 = read_u32(object_30_2 + 0x30) as usize;
            let object_30_5 = read_u32(object_30_4 + 0x30) as usize;
            let vtable_3 = read_u32(object_30_5) as usize;
            let method_3 = read_u32(vtable_3 + 0xC) as usize;
            let result_3 = call1(method_3, object_30_5 as u32);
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
                    let method_5 = read_u32(vtable_5 + 0xC) as usize;
                    let result_5 = call1(method_5, object_30_9 as u32);
                    let chosen_5: u32;
                    if result_5 != 0 {
                        chosen_5 = object_30_8 as u32;
                    } else {
                        let field_30 = read_u32(object_30_8 + 0x30);
                        let result_6 = call1(platform::rel(0x806C_5B80usize), field_30);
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
/// - Address: `0x806C5CF0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806c5cf0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C5E60` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_virtual_806c5e60(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x280) as usize;
    call1(method, this as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0x284) as usize;
    call1(method_2, this as u32);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_3 + 0xD4) as usize;
    call2(method_3, this as u32, platform::rel(0x8082_CF48u32));
    let object_394 = read_u32(this + 0x394) as usize;
    let method_4 = read_u32(object_394 + 0x1C) as usize;
    call1(method_4, (this + 0x394) as u32);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C6020` (`d_basesNP`), 200 bytes.
pub unsafe fn step_through_8007fb10_806c6020(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_B080usize));
    let global_2 = read_f32(platform::rel(0x807C_B084usize));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x698, field_ac);
    let global_3 = read_f32(platform::rel(0x807C_B088usize));
    write_f32(this + 0x69C, field_b0);
    let global_4 = read_f32(platform::rel(0x807C_B08Cusize));
    write_f32(this + 0x6A0, field_b4);
    let global_5 = read_f32(platform::rel(0x807C_B090usize));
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
    let method_call = platform::guest_fn!(0x8007_FB10, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x5B4) as u32, this as u32, (stack + 0xC) as u32, 3, field_38f, stack as u32, global_4, global_3, global_2, global);
    let field_684 = read_u32(this + 0x684);
    write_u32(this + 0x684, field_684 | 4);
    call1(0x8007_F900, (this + 0x5B4) as u32);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C60F0` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_8007fda0_806c60f0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x288) as usize;
    call1(method_2, this as u32);
    call1(0x8007_FDA0, (this + 0x5B4) as u32);
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C6150` (`d_basesNP`), 144 bytes.
pub unsafe fn step_through_801c0bd0_806c6150(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_ac, field_b0, field_b4);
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
    let result_6 = call2(0x8016_A150, (this + 0x544) as u32, (this + 0xDC) as u32);
    result_6
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C6240` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c6240() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C6250` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c6250() {
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x806C6260` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_806c6260(this: usize) -> u32 {
    let object_588 = read_u32(this + 0x588) as usize;
    let method = read_u32(object_588 + 0x14) as usize;
    let result = call1(method, (this + 0x588) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C6270` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c6270() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C6280` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c6280() {
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x806C6290` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_806c6290(this: usize) -> u32 {
    let object_588 = read_u32(this + 0x588) as usize;
    let method = read_u32(object_588 + 0x14) as usize;
    let result = call1(method, (this + 0x588) as u32);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C6370` (`d_basesNP`), 140 bytes.
pub unsafe fn step_through_8007f810_806c6370(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x5C0), 0xFFFF_FFFF);
        call2(0x8016_76A0, arg3.wrapping_add(0x588), 0xFFFF_FFFF);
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
/// - Address: `0x806C6400` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_virtual_806c6400(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2A4) as usize;
    call1(method, this as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0x2A8) as usize;
    call1(method_2, this as u32);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_3 + 0xD4) as usize;
    call2(method_3, this as u32, platform::rel(0x8082_CFC4u32));
    let object_394 = read_u32(this + 0x394) as usize;
    let method_4 = read_u32(object_394 + 0x1C) as usize;
    call1(method_4, (this + 0x394) as u32);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C65C0` (`d_basesNP`), 192 bytes.
pub unsafe fn step_through_8007fb10_806c65c0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_B080usize));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x5B4, field_ac);
    let global_2 = read_f32(platform::rel(0x807C_B098usize));
    write_f32(this + 0x5B8, field_b0);
    let global_3 = read_f32(platform::rel(0x807C_B088usize));
    write_f32(this + 0x5BC, field_b4);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(stack, global);
    write_f32(stack + 4, global);
    write_f32(stack + 8, global);
    write_f32(stack + 0xC, global_2);
    write_f32(stack + 0x10, global_3);
    write_f32(stack + 0x14, global_3);
    write_f32(stack + 0x18, global_2);
    write_u32(stack + 0x1C, 0);
    write_u32(stack + 0x20, 0);
    write_u32(stack + 0x24, 0);
    let field_38f = u32::from(read_u8(this + 0x38F));
    let method_call = platform::guest_fn!(0x8007_FB10, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x5C0) as u32, this as u32, (stack + 0xC) as u32, 3, field_38f, stack as u32, global_2, global, field_b4);
    let field_690 = read_u32(this + 0x690);
    write_u32(this + 0x690, field_690 | 4);
    call1(0x8007_F900, (this + 0x5C0) as u32);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C66E0` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_801c0bd0_806c66e0(this: usize) -> u32 {
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f64, f64, f64) -> u32);
    method_call((this + 0x7C) as u32, lfs_f64(field_ac), lfs_f64(field_b0), lfs_f64(field_b4));
    call2(0x8016_A170, (this + 0x544) as u32, (this + 0x7C) as u32);
    let result_3 = call2(0x8016_A150, (this + 0x544) as u32, (this + 0xDC) as u32);
    result_3
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x806C6740` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_806c6740(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C67A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c67a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C67B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c67b0() {
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x806C67C0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_806c67c0(this: usize) -> u32 {
    let object_588 = read_u32(this + 0x588) as usize;
    let method = read_u32(object_588 + 0x14) as usize;
    let result = call1(method, (this + 0x588) as u32);
    result
}

/// Stores 4 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x806C67D0` (`d_basesNP`), 36 bytes.
pub unsafe fn copy_into_e8_806c67d0(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x807C_B09Cusize));
    let global_2 = read_f32(platform::rel(0x807C_B0A0usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_f32(this + 0x114, global_2);
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C6800` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c6800() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C6810` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8006cde0_806c6810(this: usize) {
    let object_588 = read_u32(this + 0x588) as usize;
    let method = read_u32(object_588 + 0x14) as usize;
    call1(method, (this + 0x588) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let field_5b8 = read_f32(this + 0x5B8);
    let field_b0 = read_f32(this + 0xB0);
    let global = read_f32(platform::rel(0x807C_B0A4usize));
    if fsubs(f64::from(field_5b8), f64::from(field_b0)) > global {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32, f32) -> u32);
        method_call(this as u32, platform::rel(0x8082_CFC4u32), fsubs(f64::from(field_5b8), f64::from(field_b0)), field_5b8);
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C68A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c68a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C68B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c68b0() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C68C0` (`d_basesNP`), 188 bytes.
pub unsafe fn step_through_800955f0_806c68c0(this: usize) -> u32 {
    let object_588 = read_u32(this + 0x588) as usize;
    let method = read_u32(object_588 + 0x14) as usize;
    call1(method, (this + 0x588) as u32);
    let field_5b8 = read_f32(this + 0x5B8);
    let field_b0 = read_f32(this + 0xB0);
    let global = read_f32(platform::rel(0x807C_B0A8usize));
    write_f32(this + 0xEC, (f64::from(fsubs(f64::from(field_5b8), f64::from(field_b0))) / f64::from(global)) as f32);
    let method_call = platform::guest_fn!(0x8009_55F0, fn(u32, f32, f32) -> u32);
    let result_2 = method_call(this as u32, fsubs(f64::from(field_5b8), f64::from(field_b0)), field_5b8);
    let field_5b8_2 = read_f32(this + 0x5B8);
    let field_b0_2 = read_f32(this + 0xB0);
    let global_2 = read_f32(platform::rel(0x807C_B09Cusize));
    let chosen: f32;
    if fsubs(f64::from(field_5b8_2), f64::from(field_b0_2)) > global_2 {
        chosen = fsubs(f64::from(field_5b8_2), f64::from(field_b0_2));
    } else {
        chosen = -(fsubs(f64::from(field_5b8_2), f64::from(field_b0_2)));
    }
    let global_3 = read_f32(platform::rel(0x807C_B080usize));
    let chosen_2: u32;
    if chosen < global_3 {
        let field_5b8_3 = read_f32(this + 0x5B8);
        write_f32(this + 0xB0, field_5b8_3);
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32, f32) -> u32);
        let result_3 = method_call(this as u32, platform::rel(0x8082_CFC4u32), chosen, field_5b8_2);
        chosen_2 = result_3;
    } else {
        chosen_2 = result_2;
    }
    chosen_2
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C6980` (`d_basesNP`), 140 bytes.
pub unsafe fn step_through_8007f810_806c6980(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x5B4), 0xFFFF_FFFF);
        call2(0x8016_76A0, arg3.wrapping_add(0x588), 0xFFFF_FFFF);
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
/// - Address: `0x806C6A10` (`d_basesNP`), 1072 bytes.
pub unsafe fn step_through_8015f7c0_806c6a10() -> u32 {
    // The original's frame of 0xe0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 54]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_8F4Cusize));
    let global_2 = read_u32(platform::rel(0x807F_8F50usize));
    let global_3 = read_u32(platform::rel(0x807F_8F54usize));
    let global_4 = read_u32(platform::rel(0x807F_8F58usize));
    let global_5 = read_u32(platform::rel(0x807F_8F5Cusize));
    let global_6 = read_u32(platform::rel(0x807F_8F60usize));
    let global_7 = read_u32(platform::rel(0x807F_8F64usize));
    let global_8 = read_u32(platform::rel(0x807F_8F68usize));
    let global_9 = read_u32(platform::rel(0x807F_8F6Cusize));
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
    method_call(platform::rel(0x8082_CF48u32), platform::rel(0x807F_9000u32), platform::rel(0x807F_8F64u32), global_8, global_7, global_6, global_5, global_4);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x8082_CF48usize), platform::rel(0x807F_90B8u32));
    write_u32(platform::rel(0x8082_CF54usize), local_b0);
    write_u32(platform::rel(0x8082_CF58usize), local_b4);
    write_u32(platform::rel(0x8082_CF5Cusize), local_b8);
    write_u32(platform::rel(0x8082_CF60usize), local_a4);
    write_u32(platform::rel(0x8082_CF64usize), local_a8);
    write_u32(platform::rel(0x8082_CF68usize), local_ac);
    write_u32(platform::rel(0x8082_CF6Cusize), local_98);
    write_u32(platform::rel(0x8082_CF70usize), local_9c);
    write_u32(platform::rel(0x8082_CF74usize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_CF48u32), platform::rel(0x806C_6E40u32), platform::rel(0x8082_CF38u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_10 = read_u32(platform::rel(0x807F_8F70usize));
    let global_11 = read_u32(platform::rel(0x807F_8F74usize));
    let global_12 = read_u32(platform::rel(0x807F_8F78usize));
    let global_13 = read_u32(platform::rel(0x807F_8F7Cusize));
    let global_14 = read_u32(platform::rel(0x807F_8F80usize));
    let global_15 = read_u32(platform::rel(0x807F_8F84usize));
    let global_16 = read_u32(platform::rel(0x807F_8F88usize));
    let global_17 = read_u32(platform::rel(0x807F_8F8Cusize));
    let global_18 = read_u32(platform::rel(0x807F_8F90usize));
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
    method_call(platform::rel(0x8082_CF88u32), platform::rel(0x807F_9028u32), platform::rel(0x807F_8F88u32), global_17, global_16, global_15, global_14, global_13);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_CF88usize), platform::rel(0x807F_90B8u32));
    write_u32(platform::rel(0x8082_CF94usize), local_8c);
    write_u32(platform::rel(0x8082_CF98usize), local_90);
    write_u32(platform::rel(0x8082_CF9Cusize), local_94);
    write_u32(platform::rel(0x8082_CFA0usize), local_80);
    write_u32(platform::rel(0x8082_CFA4usize), local_84);
    write_u32(platform::rel(0x8082_CFA8usize), local_88);
    write_u32(platform::rel(0x8082_CFACusize), local_74);
    write_u32(platform::rel(0x8082_CFB0usize), local_78);
    write_u32(platform::rel(0x8082_CFB4usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_CF88u32), platform::rel(0x806C_6E40u32), platform::rel(0x8082_CF78u32), local_78, local_74, local_88, local_84, local_80);
    let global_19 = read_u32(platform::rel(0x807F_8F94usize));
    let global_20 = read_u32(platform::rel(0x807F_8F98usize));
    let global_21 = read_u32(platform::rel(0x807F_8F9Cusize));
    let global_22 = read_u32(platform::rel(0x807F_8FA0usize));
    let global_23 = read_u32(platform::rel(0x807F_8FA4usize));
    let global_24 = read_u32(platform::rel(0x807F_8FA8usize));
    let global_25 = read_u32(platform::rel(0x807F_8FACusize));
    let global_26 = read_u32(platform::rel(0x807F_8FB0usize));
    let global_27 = read_u32(platform::rel(0x807F_8FB4usize));
    write_u32(stack + 0x48, global_19);
    write_u32(stack + 0x4C, global_20);
    write_u32(stack + 0x50, global_21);
    write_u32(stack + 0x54, global_22);
    write_u32(stack + 0x58, global_23);
    write_u32(stack + 0x5C, global_24);
    write_u32(stack + 0x60, global_25);
    write_u32(stack + 0x64, global_26);
    write_u32(stack + 0x68, global_27);
    let method_call = platform::guest_fn!(platform::rel(0x806C_62A0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_5 = method_call(platform::rel(0x807F_8FACu32), global_26, global_25, global_24, global_23, global_22, global_21, global_20);
    call2(0x8015_F7C0, platform::rel(0x8082_CFC4u32), platform::rel(0x807F_904Cu32));
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_CFD0usize), local_68);
    write_u32(platform::rel(0x8082_CFD4usize), local_6c);
    write_u32(platform::rel(0x8082_CFD8usize), local_70);
    write_u32(platform::rel(0x8082_CFDCusize), local_5c);
    write_u32(platform::rel(0x8082_CFE0usize), local_60);
    write_u32(platform::rel(0x8082_CFE4usize), local_64);
    write_u32(platform::rel(0x8082_CFE8usize), local_50);
    write_u32(platform::rel(0x8082_CFECusize), local_54);
    write_u32(platform::rel(0x8082_CFF0usize), local_58);
    write_u32(platform::rel(0x8082_CFC4usize), platform::rel(0x807F_90ECu32));
    write_u32(platform::rel(0x8082_CFF4usize), result_5);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_CFC4u32), platform::rel(0x806C_6F00u32), platform::rel(0x8082_CFB8u32), local_54, local_50, local_64, local_60, local_5c);
    let global_28 = read_u32(platform::rel(0x807F_8FB8usize));
    let global_29 = read_u32(platform::rel(0x807F_8FBCusize));
    let global_30 = read_u32(platform::rel(0x807F_8FC0usize));
    let global_31 = read_u32(platform::rel(0x807F_8FC4usize));
    let global_32 = read_u32(platform::rel(0x807F_8FC8usize));
    let global_33 = read_u32(platform::rel(0x807F_8FCCusize));
    let global_34 = read_u32(platform::rel(0x807F_8FD0usize));
    let global_35 = read_u32(platform::rel(0x807F_8FD4usize));
    let global_36 = read_u32(platform::rel(0x807F_8FD8usize));
    write_u32(stack + 0x24, global_28);
    write_u32(stack + 0x28, global_29);
    write_u32(stack + 0x2C, global_30);
    write_u32(stack + 0x30, global_31);
    write_u32(stack + 0x34, global_32);
    write_u32(stack + 0x38, global_33);
    write_u32(stack + 0x3C, global_34);
    write_u32(stack + 0x40, global_35);
    write_u32(stack + 0x44, global_36);
    let method_call = platform::guest_fn!(platform::rel(0x806C_62B0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_8 = method_call(platform::rel(0x807F_8FD0u32), global_35, global_34, global_33, global_32, global_31, global_30, global_29);
    call2(0x8015_F7C0, platform::rel(0x8082_D004u32), platform::rel(0x807F_9070u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_D010usize), local_44);
    write_u32(platform::rel(0x8082_D014usize), local_48);
    write_u32(platform::rel(0x8082_D018usize), local_4c);
    write_u32(platform::rel(0x8082_D01Cusize), local_38);
    write_u32(platform::rel(0x8082_D020usize), local_3c);
    write_u32(platform::rel(0x8082_D024usize), local_40);
    write_u32(platform::rel(0x8082_D028usize), local_2c);
    write_u32(platform::rel(0x8082_D02Cusize), local_30);
    write_u32(platform::rel(0x8082_D030usize), local_34);
    write_u32(platform::rel(0x8082_D004usize), platform::rel(0x807F_90ECu32));
    write_u32(platform::rel(0x8082_D034usize), result_8);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_D004u32), platform::rel(0x806C_6F00u32), platform::rel(0x8082_CFF8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_37 = read_u32(platform::rel(0x807F_8FDCusize));
    let global_38 = read_u32(platform::rel(0x807F_8FE0usize));
    let global_39 = read_u32(platform::rel(0x807F_8FE4usize));
    let global_40 = read_u32(platform::rel(0x807F_8FE8usize));
    let global_41 = read_u32(platform::rel(0x807F_8FECusize));
    let global_42 = read_u32(platform::rel(0x807F_8FF0usize));
    let global_43 = read_u32(platform::rel(0x807F_8FF4usize));
    let global_44 = read_u32(platform::rel(0x807F_8FF8usize));
    let global_45 = read_u32(platform::rel(0x807F_8FFCusize));
    write_u32(stack, global_37);
    write_u32(stack + 4, global_38);
    write_u32(stack + 8, global_39);
    write_u32(stack + 0xC, global_40);
    write_u32(stack + 0x10, global_41);
    write_u32(stack + 0x14, global_42);
    write_u32(stack + 0x18, global_43);
    write_u32(stack + 0x1C, global_44);
    write_u32(stack + 0x20, global_45);
    let method_call = platform::guest_fn!(platform::rel(0x806C_62C0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_11 = method_call(platform::rel(0x807F_8FF4u32), global_44, global_43, global_42, global_41, global_40, global_39, global_38);
    call2(0x8015_F7C0, platform::rel(0x8082_D044u32), platform::rel(0x807F_9094u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_D050usize), local_20);
    write_u32(platform::rel(0x8082_D054usize), local_24);
    write_u32(platform::rel(0x8082_D058usize), local_28);
    write_u32(platform::rel(0x8082_D05Cusize), local_14);
    write_u32(platform::rel(0x8082_D060usize), local_18);
    write_u32(platform::rel(0x8082_D064usize), local_1c);
    write_u32(platform::rel(0x8082_D068usize), local_8);
    write_u32(platform::rel(0x8082_D06Cusize), local_c);
    write_u32(platform::rel(0x8082_D070usize), local_10);
    write_u32(platform::rel(0x8082_D044usize), platform::rel(0x807F_90ECu32));
    write_u32(platform::rel(0x8082_D074usize), result_11);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_13 = method_call(platform::rel(0x8082_D044u32), platform::rel(0x806C_6F00u32), platform::rel(0x8082_D038u32), local_c, local_8, local_1c, local_18, local_14);
    result_13
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806C6EA0` (`d_basesNP`), 88 bytes.
pub unsafe fn destroy_806c6ea0(arg3: u32, arg4: u32) {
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
/// - Address: `0x806C6F60` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_806c7040_806c6f60(this: usize) -> u32 {
    let object_30 = read_u32(this + 0x30) as usize;
    let vtable = read_u32(object_30) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, object_30 as u32);
    let chosen: u32;
    if result == 0 {
        let object_30_2 = read_u32(this + 0x30) as usize;
        let object_30_3 = read_u32(object_30_2 + 0x30) as usize;
        let vtable_2 = read_u32(object_30_3) as usize;
        let method_2 = read_u32(vtable_2 + 0xC) as usize;
        let result_2 = call1(method_2, object_30_3 as u32);
        let chosen_2: u32;
        if result_2 == 0 {
            let object_30_4 = read_u32(object_30_2 + 0x30) as usize;
            let object_30_5 = read_u32(object_30_4 + 0x30) as usize;
            let vtable_3 = read_u32(object_30_5) as usize;
            let method_3 = read_u32(vtable_3 + 0xC) as usize;
            let result_3 = call1(method_3, object_30_5 as u32);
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
                    let method_5 = read_u32(vtable_5 + 0xC) as usize;
                    let result_5 = call1(method_5, object_30_9 as u32);
                    let chosen_5: u32;
                    if result_5 != 0 {
                        chosen_5 = object_30_8 as u32;
                    } else {
                        let field_30 = read_u32(object_30_8 + 0x30);
                        let result_6 = call1(platform::rel(0x806C_7040usize), field_30);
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
/// - Address: `0x806C71B0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806c71b0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806C72D0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806c72d0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C75F0` (`d_basesNP`), 176 bytes.
pub unsafe fn step_through_80064f50_806c75f0(this: usize) -> u32 {
    let result = call2(0x8006_4F50, this as u32, 0);
    if result == 0 {
        let field_49a = u32::from(read_u8(this + 0x49A));
        if field_49a != 0 {
            let field_496 = read_u16(this + 0x496) as i16 as u32;
            if (field_496 as i32) > 0 {
                let object_394 = read_u32(this + 0x394) as usize;
                let method = read_u32(object_394 + 0x10) as usize;
                call1(method, (this + 0x394) as u32);
                let field_104 = read_u16(this + 0x104) as i16 as u32;
                write_u16(this + 0x470, field_104 as u16);
                let object_430 = read_u32(this + 0x430) as usize;
                let method_2 = read_u32(object_430 + 0xC) as usize;
                call1(method_2, (this + 0x430) as u32);
                return 1;
            }
            call1(0x8016_2510, this as u32);
            let object_34c = read_u32(this + 0x34C) as usize;
            if (object_34c as u32) != 0 {
                write_u8(object_34c, 0);
            }
        } else {
            let object_394_2 = read_u32(this + 0x394) as usize;
            let method_3 = read_u32(object_394_2 + 0x10) as usize;
            call1(method_3, (this + 0x394) as u32);
            let field_104_2 = read_u16(this + 0x104) as i16 as u32;
            write_u16(this + 0x470, field_104_2 as u16);
            let object_430_2 = read_u32(this + 0x430) as usize;
            let method_4 = read_u32(object_430_2 + 0xC) as usize;
            call1(method_4, (this + 0x430) as u32);
        }
    }
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C7760` (`d_basesNP`), 116 bytes.
pub unsafe fn step_through_8016a5d0_806c7760(this: usize) -> u32 {
    let field_490 = read_u32(this + 0x490);
    let chosen: u32;
    if field_490 != 0 {
        write_u8(this + 0x49D, 1);
        chosen = 0;
    } else {
        let result = call1(0x8016_A5D0, this as u32);
        let field_3e4 = read_u32(this + 0x3E4);
        if field_3e4 != result {
            let object_3f0 = read_u32(this + 0x3F0) as usize;
            let method = read_u32(object_3f0 + 0x10) as usize;
            call1(method, (this + 0x3F0) as u32);
        }
        call1(0x800D_AED0, (this + 0x430) as u32);
        chosen = 1;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C7B80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c7b80() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C7B90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c7b90() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C7C00` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c7c00() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C7C10` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c7c10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C7EC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c7ec0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C7ED0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c7ed0() {
}

/// Calls `0x806C7A20`.
///
/// # Original (untabled)
/// - Address: `0x806C7EE0` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_806c7a20_806c7ee0(arg3: u32) -> u32 {
    let result = call2(platform::rel(0x806C_7A20usize), arg3, 0);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C7EF0` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_800dae00_806c7ef0(arg3: u32, arg4: u32) {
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

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C7F80` (`d_basesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_806c7f80() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_9268usize));
    let global_2 = read_u32(platform::rel(0x807F_926Cusize));
    let global_3 = read_u32(platform::rel(0x807F_9270usize));
    let global_4 = read_u32(platform::rel(0x807F_9274usize));
    let global_5 = read_u32(platform::rel(0x807F_9278usize));
    let global_6 = read_u32(platform::rel(0x807F_927Cusize));
    let global_7 = read_u32(platform::rel(0x807F_9280usize));
    let global_8 = read_u32(platform::rel(0x807F_9284usize));
    let global_9 = read_u32(platform::rel(0x807F_9288usize));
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
    method_call(platform::rel(0x8082_D088u32), platform::rel(0x807F_92D4u32), platform::rel(0x807F_9280u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_D088usize), platform::rel(0x807F_9334u32));
    write_u32(platform::rel(0x8082_D094usize), local_68);
    write_u32(platform::rel(0x8082_D098usize), local_6c);
    write_u32(platform::rel(0x8082_D09Cusize), local_70);
    write_u32(platform::rel(0x8082_D0A0usize), local_5c);
    write_u32(platform::rel(0x8082_D0A4usize), local_60);
    write_u32(platform::rel(0x8082_D0A8usize), local_64);
    write_u32(platform::rel(0x8082_D0ACusize), local_50);
    write_u32(platform::rel(0x8082_D0B0usize), local_54);
    write_u32(platform::rel(0x8082_D0B4usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_D088u32), platform::rel(0x806C_8200u32), platform::rel(0x8082_D078u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x807F_928Cusize));
    let global_11 = read_u32(platform::rel(0x807F_9290usize));
    let global_12 = read_u32(platform::rel(0x807F_9294usize));
    let global_13 = read_u32(platform::rel(0x807F_9298usize));
    let global_14 = read_u32(platform::rel(0x807F_929Cusize));
    let global_15 = read_u32(platform::rel(0x807F_92A0usize));
    let global_16 = read_u32(platform::rel(0x807F_92A4usize));
    let global_17 = read_u32(platform::rel(0x807F_92A8usize));
    let global_18 = read_u32(platform::rel(0x807F_92ACusize));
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
    method_call(platform::rel(0x8082_D0C8u32), platform::rel(0x807F_92F4u32), platform::rel(0x807F_92A4u32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_D0C8usize), platform::rel(0x807F_9334u32));
    write_u32(platform::rel(0x8082_D0D4usize), local_44);
    write_u32(platform::rel(0x8082_D0D8usize), local_48);
    write_u32(platform::rel(0x8082_D0DCusize), local_4c);
    write_u32(platform::rel(0x8082_D0E0usize), local_38);
    write_u32(platform::rel(0x8082_D0E4usize), local_3c);
    write_u32(platform::rel(0x8082_D0E8usize), local_40);
    write_u32(platform::rel(0x8082_D0ECusize), local_2c);
    write_u32(platform::rel(0x8082_D0F0usize), local_30);
    write_u32(platform::rel(0x8082_D0F4usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_D0C8u32), platform::rel(0x806C_8200u32), platform::rel(0x8082_D0B8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x807F_92B0usize));
    let global_20 = read_u32(platform::rel(0x807F_92B4usize));
    let global_21 = read_u32(platform::rel(0x807F_92B8usize));
    let global_22 = read_u32(platform::rel(0x807F_92BCusize));
    let global_23 = read_u32(platform::rel(0x807F_92C0usize));
    let global_24 = read_u32(platform::rel(0x807F_92C4usize));
    let global_25 = read_u32(platform::rel(0x807F_92C8usize));
    let global_26 = read_u32(platform::rel(0x807F_92CCusize));
    let global_27 = read_u32(platform::rel(0x807F_92D0usize));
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
    method_call(platform::rel(0x8082_D108u32), platform::rel(0x807F_9314u32), platform::rel(0x807F_92C8u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_D108usize), platform::rel(0x807F_9334u32));
    write_u32(platform::rel(0x8082_D114usize), local_20);
    write_u32(platform::rel(0x8082_D118usize), local_24);
    write_u32(platform::rel(0x8082_D11Cusize), local_28);
    write_u32(platform::rel(0x8082_D120usize), local_14);
    write_u32(platform::rel(0x8082_D124usize), local_18);
    write_u32(platform::rel(0x8082_D128usize), local_1c);
    write_u32(platform::rel(0x8082_D12Cusize), global_19);
    write_u32(platform::rel(0x8082_D130usize), local_c);
    write_u32(platform::rel(0x8082_D134usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8082_D108u32), platform::rel(0x806C_8200u32), platform::rel(0x8082_D0F8u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C8260` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806c8260(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806C82F0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806c82f0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806C8480` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_806c8480(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C89C0` (`d_basesNP`), 96 bytes.
pub unsafe fn step_through_80064f50_806c89c0(this: usize) -> u32 {
    let result = call2(0x8006_4F50, this as u32, 0);
    if result == 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x10) as usize;
        call1(method, (this + 0x394) as u32);
        call1(0x8007_FDA0, (this + 0x480) as u32);
    }
    1
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x806C8A50` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_8007f950_806c8a50(arg3: u32) -> u32 {
    call1(0x8007_F950, arg3.wrapping_add(0x480));
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C8A80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c8a80() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C8A90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c8a90() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C8AA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c8aa0() {
}

/// Writes fixed values, starting at `+0x102`.
///
/// # Original (untabled)
/// - Address: `0x806C8AB0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_102_806c8ab0(this: usize) {
    write_u16(this + 0x102, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806C8AC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806c8ac0() {
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x806C8B30` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_806c8b30(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x806C8B40` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_806c8b40(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x806C8B50` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_806c8b50(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806C8B60` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_806c8b60(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x806C8B70` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_806c8b70(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x806C8B80` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_806c8b80(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x806C8B90` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_806c8b90(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x806C8BA0` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_806c8ba0(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x806C8C00` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_806c8c00(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x806C8C10` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_806c8c10(this: usize) -> u32 {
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
/// - Address: `0x806C8C30` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_806c8c30(this: usize) -> u32 {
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
/// - Address: `0x806C8C50` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_806c8c50(this: usize) -> u32 {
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
/// - Address: `0x806C8C70` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_806c8c70(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x806C8C80` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_806c8c80(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C8C90` (`d_basesNP`), 172 bytes.
pub unsafe fn step_through_8007f810_806c8c90(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x480), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x408) != 0 {
            if arg3.wrapping_add(0x408) != 0 {
                if arg3.wrapping_add(0x408) != 0 {
                    if arg3.wrapping_add(0x420) != 0 {
                        call2(0x8015_F9F0, arg3.wrapping_add(0x420), 0);
                    }
                }
            }
        }
        call4(0x802D_CA98, arg3.wrapping_add(0x3F0), 0x8016_A340, 0xC, 2);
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
/// - Address: `0x806C8D40` (`d_basesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_806c8d40() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_95B8usize));
    let global_2 = read_u32(platform::rel(0x807F_95BCusize));
    let global_3 = read_u32(platform::rel(0x807F_95C0usize));
    let global_4 = read_u32(platform::rel(0x807F_95C4usize));
    let global_5 = read_u32(platform::rel(0x807F_95C8usize));
    let global_6 = read_u32(platform::rel(0x807F_95CCusize));
    let global_7 = read_u32(platform::rel(0x807F_95D0usize));
    let global_8 = read_u32(platform::rel(0x807F_95D4usize));
    let global_9 = read_u32(platform::rel(0x807F_95D8usize));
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
    method_call(platform::rel(0x8082_D148u32), platform::rel(0x807F_9600u32), platform::rel(0x807F_95D0u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_D148usize), platform::rel(0x807F_9644u32));
    write_u32(platform::rel(0x8082_D154usize), local_44);
    write_u32(platform::rel(0x8082_D158usize), local_48);
    write_u32(platform::rel(0x8082_D15Cusize), local_4c);
    write_u32(platform::rel(0x8082_D160usize), local_38);
    write_u32(platform::rel(0x8082_D164usize), local_3c);
    write_u32(platform::rel(0x8082_D168usize), local_40);
    write_u32(platform::rel(0x8082_D16Cusize), local_2c);
    write_u32(platform::rel(0x8082_D170usize), local_30);
    write_u32(platform::rel(0x8082_D174usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_D148u32), platform::rel(0x806C_8F00u32), platform::rel(0x8082_D138u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x807F_95DCusize));
    let global_11 = read_u32(platform::rel(0x807F_95E0usize));
    let global_12 = read_u32(platform::rel(0x807F_95E4usize));
    let global_13 = read_u32(platform::rel(0x807F_95E8usize));
    let global_14 = read_u32(platform::rel(0x807F_95ECusize));
    let global_15 = read_u32(platform::rel(0x807F_95F0usize));
    let global_16 = read_u32(platform::rel(0x807F_95F4usize));
    let global_17 = read_u32(platform::rel(0x807F_95F8usize));
    let global_18 = read_u32(platform::rel(0x807F_95FCusize));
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
    method_call(platform::rel(0x8082_D188u32), platform::rel(0x807F_9620u32), platform::rel(0x807F_95F4u32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_D188usize), platform::rel(0x807F_9644u32));
    write_u32(platform::rel(0x8082_D194usize), local_20);
    write_u32(platform::rel(0x8082_D198usize), local_24);
    write_u32(platform::rel(0x8082_D19Cusize), local_28);
    write_u32(platform::rel(0x8082_D1A0usize), local_14);
    write_u32(platform::rel(0x8082_D1A4usize), local_18);
    write_u32(platform::rel(0x8082_D1A8usize), local_1c);
    write_u32(platform::rel(0x8082_D1ACusize), global_10);
    write_u32(platform::rel(0x8082_D1B0usize), local_c);
    write_u32(platform::rel(0x8082_D1B4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8082_D188u32), platform::rel(0x806C_8F00u32), platform::rel(0x8082_D178u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C8F60` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806c8f60(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806C8FF0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806c8ff0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C9330` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_80064f50_806c9330(this: usize) -> u32 {
    let result = call2(0x8006_4F50, this as u32, 0);
    let chosen: u32;
    if result != 0 {
        chosen = 1;
    } else {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x10) as usize;
        call1(method, (this + 0x394) as u32);
        let result_3 = call1(0x8004_5450, this as u32);
        chosen = result_3;
    }
    chosen
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C9390` (`d_basesNP`), 120 bytes.
pub unsafe fn step_through_8006ced0_806c9390(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    call2(0x8006_CED0, stack as u32, this as u32);
    let local_8 = read_f32(stack);
    let local_c = read_f32(stack + 4);
    let local_10 = read_f32(stack + 8);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x10) as u32, local_8, local_c, local_10);
    call2(0x8016_A170, (this + 0x4E0) as u32, (stack + 0x10) as u32);
    call2(0x8016_A150, (this + 0x4E0) as u32, (this + 0xDC) as u32);
    let object_4e0 = read_u32(this + 0x4E0) as usize;
    let method = read_u32(object_4e0 + 0x14) as usize;
    call1(method, (this + 0x4E0) as u32);
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C9410` (`d_basesNP`), 144 bytes.
pub unsafe fn step_through_8016a340_806c9410(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_A340, arg3.wrapping_add(0x4E0), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x4C0), 0xFFFF_FFFF);
        if arg3 != 0 {
            call2(0x8007_F810, arg3.wrapping_add(0x3DC), 0xFFFF_FFFF);
            if arg3 != 0 {
                call2(0x8006_71B0, arg3, 0);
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
/// - Address: `0x806C99D0` (`d_basesNP`), 280 bytes.
pub unsafe fn step_through_806c9600_806c99d0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_B1E4usize));
    let field_4 = read_u32(this + 4);
    write_u32(stack, 0x4330_0000);
    let global_2 = read_f32(platform::rel(0x807C_B1DCusize));
    write_u32(stack + 4, field_4 & 0xF);
    let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_B1F8usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_B1F8usize) + 4)));
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    let global_4 = read_f32(platform::rel(0x807C_B1D8usize));
    let global_5 = read_f32(platform::rel(0x807C_B1E0usize));
    let global_6 = read_f32(platform::rel(0x807C_B1E8usize));
    let global_7 = read_f32(platform::rel(0x807C_B1ECusize));
    write_f32(this + 0x320, global_5);
    let global_8 = read_f32(platform::rel(0x807C_B1D0usize));
    write_f32(this + 0x624, (f64::from(global_2) * f64::from(fsubs(local_8, global_3))) as f32);
    write_f32(this + 0x324, global);
    write_f32(this + 0x318, global_6);
    write_f32(this + 0x31C, global_2);
    write_f32(this + 0xD0, (f64::from(global_7) * f64::from((f64::from(global_2) * f64::from(fsubs(local_8, global_3))) as f32)) as f32);
    write_f32(this + 0xD4, global);
    write_f32(this + 0xD8, global_4);
    let method_call = platform::guest_fn!(platform::rel(0x806C_9600usize), fn(u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, field_4 & 0xF, fsubs(f64::from((f64::from(global_7) * f64::from((f64::from(global_2) * f64::from(fsubs(local_8, global_3))) as f32)) as f32), f64::from(global_2)), global_4, global_8, global_6, global, global_2);
    let global_9 = read_f32(platform::rel(0x807C_B1D8usize));
    let global_10 = read_f32(platform::rel(0x807C_B1F0usize));
    let global_11 = u32::from(read_u8(0x8042_9D28));
    write_u8(this + 0x60E, global_11 as u8);
    let global_12 = read_f32(platform::rel(0x807C_B1F4usize));
    let method_call = platform::guest_fn!(0x800D_B180, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x5C4) as u32, this as u32, 0, 1, 0, global_9, global_9, global_9, fadds(f64::from(global_10), f64::from((f64::from(global_2) * f64::from(fsubs(local_8, global_3))) as f32)), global_12);
    write_u32(this + 0x600, 4);
    call1(0x800D_AE80, (this + 0x5C4) as u32);
    let result_4 = call1(0x8004_2B40, this as u32);
    call1(platform::rel(0x806C_9690usize), this as u32);
    result_4
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C9AF0` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_80064f50_806c9af0(this: usize) -> u32 {
    let result = call2(0x8006_4F50, this as u32, 0);
    if result == 0 {
        let result_2 = call1(platform::rel(0x806C_9940usize), this as u32);
        write_u8(this + 0x3DA, result_2 as u8);
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x10) as usize;
        call1(method, (this + 0x394) as u32);
        call1(platform::rel(0x806C_9690usize), this as u32);
        let object_5c4 = read_u32(this + 0x5C4) as usize;
        let method_2 = read_u32(object_5c4 + 0xC) as usize;
        call1(method_2, (this + 0x5C4) as u32);
    }
    1
}

/// Calls `0x800DAED0`.
///
/// # Original (untabled)
/// - Address: `0x806C9BD0` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_800daed0_806c9bd0(arg3: u32) -> u32 {
    call1(0x800D_AED0, arg3.wrapping_add(0x5C4));
    1
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C9C00` (`d_basesNP`), 232 bytes.
pub unsafe fn step_through_800dae00_806c9c00(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x5C4) != 0 {
            call2(0x800D_AE00, arg3.wrapping_add(0x5C4), 0);
        }
        if arg3.wrapping_add(0x3F8) != 0 {
            call2(0x8016_6A70, arg3.wrapping_add(0x58C), 0xFFFF_FFFF);
            call2(0x8016_9D20, arg3.wrapping_add(0x54C), 0xFFFF_FFFF);
            if arg3.wrapping_add(0x3FC) != 0 {
                call4(0x802D_CA98, arg3.wrapping_add(0x4C8), 0x8016_6A70, 0x2C, 3);
                if arg3.wrapping_add(0x3FC) != 0 {
                    call4(0x802D_CA98, arg3.wrapping_add(0x3FC), 0x8016_9D20, 0x40, 3);
                }
            }
        }
        call2(0x8006_9060, arg3.wrapping_add(0x3DC), 0xFFFF_FFFF);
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
/// - Address: `0x806C9CF0` (`d_basesNP`), 156 bytes.
pub unsafe fn create_806c9cf0() -> u32 {
    let result = call1(0x8016_28C0, 0x598);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u8(result.wrapping_add(0x3D0) as usize, 0);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807F_9980u32));
        call1(0x8006_9020, result.wrapping_add(0x3D4));
        write_u32(result.wrapping_add(0x3F0) as usize, 0);
        call5(0x802D_C9A0, result.wrapping_add(0x3F4), 0x8016_9CD0, 0x8016_9D20, 0x40, 3);
        call1(0x800D_B130, result.wrapping_add(0x508));
    }
    result
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806C9D90` (`d_basesNP`), 636 bytes.
pub unsafe fn step_through_800437d0_806c9d90(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    call2(0x8004_37D0, (this + 0xDC) as u32, (this + 0xB4) as u32);
    let field_4 = read_u32(this + 4);
    write_u32(stack + 0x10, 0x4330_0000);
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_B220usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_B220usize) + 4)));
    write_u32(stack + 0x14, ((field_4 & 0xF).wrapping_add(1)) << 3);
    let local_18 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    if (field_4 >> 4) & 0xF == 0 {
        let global_2 = read_f32(platform::rel(0x807C_B208usize));
        write_f32(stack + 4, global_2);
        write_f32(stack, -(fsubs(local_18, global)));
        write_f32(stack + 8, global_2);
    } else {
        let global_3 = read_f32(platform::rel(0x807C_B208usize));
        let global_4 = read_f32(platform::rel(0x807C_B20Cusize));
        write_f32(stack, global_4);
        write_f32(stack + 4, global_3);
        write_f32(stack + 8, global_3);
    }
    let chosen: u32;
    if (field_4 >> 20) & 0xF == 1 {
        chosen = 1;
    } else {
        let chosen_2: u32;
        if (field_4 >> 20) & 0xF == 2 {
            chosen_2 = 4;
        } else {
            let chosen_3: u32;
            if (field_4 >> 20) & 0xF == 3 {
                chosen_3 = 5;
            } else {
                chosen_3 = 0;
            }
            chosen_2 = chosen_3;
        }
        chosen = chosen_2;
    }
    let local_8 = read_f32(stack);
    let local_c = read_f32(stack + 4);
    let local_10 = read_f32(stack + 8);
    write_u32(this + 0x500, (field_4 & 0xF).wrapping_add(1));
    write_f32(this + 0x4CC, local_8);
    write_f32(this + 0x4D0, local_c);
    write_f32(this + 0x4D4, local_10);
    write_u32(this + 0x504, chosen);
    write_u16(this + 0x4F0, 0);
    write_u16(this + 0x4F2, 0);
    write_u16(this + 0x4F4, 0);
    let method_call = platform::guest_fn!(0x800C_06C0, fn(u32, u32, f32, f32) -> u32);
    method_call((this + 0x3D4) as u32, chosen, local_c, local_8);
    write_u32(stack + 0x1C, (field_4 & 0xF).wrapping_add(1));
    let global_5 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_B220usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_B220usize) + 4)));
    write_u32(stack + 0x18, 0x4330_0000);
    let local_20 = f64::from_bits((u64::from(read_u32(stack + 0x18)) << 32) | u64::from(read_u32(stack + 0x18 + 4)));
    write_u32(stack + 0x14, ((field_4 & 0xF).wrapping_add(1)) << 4);
    let global_6 = read_f32(platform::rel(0x807C_B210usize));
    write_u32(stack + 0x10, 0x4330_0000);
    let local_18_2 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    write_f32(this + 0xDC, (f64::from(global_6) * f64::from(fsubs(local_20, global_5))) as f32);
    write_f32(this + 0x574, fsubs(local_18_2, global_5));
    if ((field_4 & 0xF).wrapping_add(1)) & 1 == 0 {
        let field_4_2 = read_u32(this + 4);
        if (field_4_2 >> 4) & 0xF != 1 {
            let field_ac = read_f32(this + 0xAC);
            let global_7 = read_f32(platform::rel(0x807C_B214usize));
            write_f32(this + 0xAC, fadds(f64::from(field_ac), f64::from(global_7)));
        }
    }
    let field_4_3 = read_u32(this + 4);
    let global_8 = u32::from(read_u8(0x8042_9D28));
    write_u8(this + 0x552, global_8 as u8);
    if (field_4_3 >> 4) & 0xF == 0 {
        let global_9 = read_f32(platform::rel(0x807C_B218usize));
        let global_10 = read_f32(platform::rel(0x807C_B208usize));
        let global_11 = read_f32(0x8042_B7A8);
        let method_call = platform::guest_fn!(0x800D_B180, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
        method_call((this + 0x508) as u32, this as u32, 0, 1, 0, global_10, global_10, global_11, fadds(f64::from(global_9), f64::from(fsubs(local_18, global))), -(fadds(f64::from(global_9), f64::from(fsubs(local_18, global)))));
    } else {
        let field_574 = read_f32(this + 0x574);
        let global_12 = read_f32(platform::rel(0x807C_B214usize));
        let global_13 = read_f32(0x8042_B7A8);
        let global_14 = read_f32(platform::rel(0x807C_B208usize));
        let global_15 = read_f32(platform::rel(0x807C_B218usize));
        let global_16 = read_f32(platform::rel(0x807C_B21Cusize));
        let method_call = platform::guest_fn!(0x800D_B180, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
        method_call((this + 0x508) as u32, this as u32, 0, 1, 0, global_14, global_14, global_13, fadds(f64::from(global_15), f64::from(fsubs(f64::from(field_574), f64::from(global_12)))), global_16);
    }
    call1(0x800D_AE80, (this + 0x508) as u32);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call2(method, (this + 0x394) as u32, platform::rel(0x8082_D1C8u32));
    let field_574_2 = read_f32(this + 0x574);
    let method_call = platform::guest_fn!(0x800C_0750, fn(u32, u32, f32) -> u32);
    let result_7 = method_call((this + 0x3D4) as u32, (this + 0xAC) as u32, field_574_2);
    let global_17 = read_f32(platform::rel(0x807C_B208usize));
    let field_4_4 = read_u32(this + 4);
    write_f32(this + 0x320, global_17);
    write_f32(this + 0x324, global_17);
    let result_8 = call1(0x8005_FFB0, result_7);
    if result_8 < ((field_4_4 >> 8) & 0xF).wrapping_add(1) {
        call1(0x8016_2510, this as u32);
    }
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806CA010` (`d_basesNP`), 184 bytes.
pub unsafe fn step_through_80064f50_806ca010(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let object_508 = read_u32(this + 0x508) as usize;
    let method_2 = read_u32(object_508 + 0xC) as usize;
    call1(method_2, (this + 0x508) as u32);
    call2(0x8006_4F50, this as u32, 0);
    let field_574 = read_f32(this + 0x574);
    let method_call = platform::guest_fn!(0x800C_0750, fn(u32, u32, f32) -> u32);
    method_call((this + 0x3D4) as u32, (this + 0xAC) as u32, field_574);
    let field_4 = read_u32(this + 4);
    if (field_4 >> 4) & 0xF == 1 {
        let object_60 = read_u32(this + 0x60) as usize;
        let field_574_2 = read_f32(this + 0x574);
        let global = read_f32(platform::rel(0x807C_B210usize));
        let field_ac = read_f32(this + 0xAC);
        let global_2 = read_f32(platform::rel(0x807C_B214usize));
        let method_3 = read_u32(object_60 + 0xE0) as usize;
        let method_call = platform::guest_fn!(method_3, fn(u32, f32, f32, f32) -> u32);
        method_call(this as u32, fadds(f64::from((f64::from(global) * f64::from(field_574_2)) as f32), f64::from(fsubs(f64::from(field_ac), f64::from(global_2)))), field_574_2, (f64::from(global) * f64::from(field_574_2)) as f32);
    }
    1
}

/// Calls `0x800C07B0`.
///
/// # Original (untabled)
/// - Address: `0x806CA0D0` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_800c07b0_806ca0d0(arg3: u32) -> u32 {
    call1(0x800C_07B0, arg3.wrapping_add(0x3D4));
    1
}

/// Calls `0x800DAED0`.
///
/// # Original (untabled)
/// - Address: `0x806CA100` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_800daed0_806ca100(arg3: u32) -> u32 {
    call1(0x800D_AED0, arg3.wrapping_add(0x508));
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806CA220` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806ca220() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806CA230` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806ca230() {
}

/// Stores 4 fields, starting at `+0x584`.
///
/// # Original (untabled)
/// - Address: `0x806CA2C0` (`d_basesNP`), 36 bytes.
pub unsafe fn copy_into_584_806ca2c0(this: usize) -> f32 {
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x584, field_ac);
    write_f32(this + 0x588, field_b0);
    write_f32(this + 0x58C, field_b4);
    write_u32(this + 0x580, 0);
    field_b0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806CA2F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806ca2f0() {
}

/// Stores 11 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x806CA3F0` (`d_basesNP`), 100 bytes.
pub unsafe fn copy_into_e8_806ca3f0(this: usize, value1: f32) -> f32 {
    let field_4 = read_u32(this + 4);
    let global = read_f32(platform::rel(0x807C_B208usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    if (field_4 >> 4) & 0xF == 0 {
        let global_2 = read_f32(platform::rel(0x807C_B228usize));
        let global_3 = read_f32(platform::rel(0x807C_B22Cusize));
        write_f32(this + 0xF4, global);
        write_f32(this + 0xF8, global_2);
        write_f32(this + 0xFC, global);
        write_f32(this + 0x114, global_3);
        return global_2;
    }
    let global_4 = read_f32(platform::rel(0x807F_997Cusize));
    write_f32(this + 0xF8, global_4);
    write_f32(this + 0xF4, global);
    write_f32(this + 0xFC, global);
    let global_5 = read_f32(platform::rel(0x807F_9978usize));
    write_f32(this + 0x114, global_5);
    value1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806CA460` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806ca460() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806CA4B0` (`d_basesNP`), 168 bytes.
pub unsafe fn step_through_800dae00_806ca4b0(arg3: u32, arg4: u32) {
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
/// - Address: `0x806CA560` (`d_basesNP`), 692 bytes.
pub unsafe fn step_through_8015f7c0_806ca560() -> u32 {
    // The original's frame of 0xa0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 38]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_9A64usize));
    let global_2 = read_u32(platform::rel(0x807F_9A68usize));
    let global_3 = read_u32(platform::rel(0x807F_9A6Cusize));
    let global_4 = read_u32(platform::rel(0x807F_9A70usize));
    let global_5 = read_u32(platform::rel(0x807F_9A74usize));
    let global_6 = read_u32(platform::rel(0x807F_9A78usize));
    let global_7 = read_u32(platform::rel(0x807F_9A7Cusize));
    let global_8 = read_u32(platform::rel(0x807F_9A80usize));
    let global_9 = read_u32(platform::rel(0x807F_9A84usize));
    write_u32(stack + 0x50, global);
    write_u32(stack + 0x54, global_2);
    write_u32(stack + 0x58, global_3);
    write_u32(stack + 0x5C, global_4);
    write_u32(stack + 0x60, global_5);
    write_u32(stack + 0x64, global_6);
    write_u32(stack + 0x68, global_7);
    write_u32(stack + 0x6C, global_8);
    write_u32(stack + 0x70, global_9);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_D1C8u32), platform::rel(0x807F_9AD0u32), platform::rel(0x807F_9A7Cu32), global_8, global_7, global_6, global_5, global_4);
    let local_70 = read_u32(stack + 0x68);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_64 = read_u32(stack + 0x5C);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_58 = read_u32(stack + 0x50);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    write_u32(platform::rel(0x8082_D1C8usize), platform::rel(0x807F_9B28u32));
    write_u32(platform::rel(0x8082_D1D4usize), local_70);
    write_u32(platform::rel(0x8082_D1D8usize), local_74);
    write_u32(platform::rel(0x8082_D1DCusize), local_78);
    write_u32(platform::rel(0x8082_D1E0usize), local_64);
    write_u32(platform::rel(0x8082_D1E4usize), local_68);
    write_u32(platform::rel(0x8082_D1E8usize), local_6c);
    write_u32(platform::rel(0x8082_D1ECusize), local_58);
    write_u32(platform::rel(0x8082_D1F0usize), local_5c);
    write_u32(platform::rel(0x8082_D1F4usize), local_60);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_D1C8u32), platform::rel(0x806C_A820u32), platform::rel(0x8082_D1B8u32), local_5c, local_58, local_6c, local_68, local_64);
    let global_10 = read_u32(platform::rel(0x807F_9A88usize));
    let global_11 = read_u32(platform::rel(0x807F_9A8Cusize));
    let global_12 = read_u32(platform::rel(0x807F_9A90usize));
    let global_13 = read_u32(platform::rel(0x807F_9A94usize));
    let global_14 = read_u32(platform::rel(0x807F_9A98usize));
    let global_15 = read_u32(platform::rel(0x807F_9A9Cusize));
    let global_16 = read_u32(platform::rel(0x807F_9AA0usize));
    let global_17 = read_u32(platform::rel(0x807F_9AA4usize));
    let global_18 = read_u32(platform::rel(0x807F_9AA8usize));
    write_u32(stack + 0x2C, global_10);
    write_u32(stack + 0x30, global_11);
    write_u32(stack + 0x34, global_12);
    write_u32(stack + 0x38, global_13);
    write_u32(stack + 0x3C, global_14);
    write_u32(stack + 0x40, global_15);
    write_u32(stack + 0x44, global_16);
    write_u32(stack + 0x48, global_17);
    write_u32(stack + 0x4C, global_18);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_D208u32), platform::rel(0x807F_9AECu32), platform::rel(0x807F_9AA0u32), global_17, global_16, global_15, global_14, global_13);
    let local_4c = read_u32(stack + 0x44);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_40 = read_u32(stack + 0x38);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_34 = read_u32(stack + 0x2C);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    write_u32(platform::rel(0x8082_D208usize), platform::rel(0x807F_9B28u32));
    write_u32(platform::rel(0x8082_D214usize), local_4c);
    write_u32(platform::rel(0x8082_D218usize), local_50);
    write_u32(platform::rel(0x8082_D21Cusize), local_54);
    write_u32(platform::rel(0x8082_D220usize), local_40);
    write_u32(platform::rel(0x8082_D224usize), local_44);
    write_u32(platform::rel(0x8082_D228usize), local_48);
    write_u32(platform::rel(0x8082_D22Cusize), local_34);
    write_u32(platform::rel(0x8082_D230usize), local_38);
    write_u32(platform::rel(0x8082_D234usize), local_3c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_D208u32), platform::rel(0x806C_A820u32), platform::rel(0x8082_D1F8u32), local_38, local_34, local_48, local_44, local_40);
    let global_19 = read_u32(platform::rel(0x807F_9AACusize));
    let global_20 = read_u32(platform::rel(0x807F_9AB0usize));
    let global_21 = read_u32(platform::rel(0x807F_9AB4usize));
    let global_22 = read_u32(platform::rel(0x807F_9AB8usize));
    let global_23 = read_u32(platform::rel(0x807F_9ABCusize));
    let global_24 = read_u32(platform::rel(0x807F_9AC0usize));
    let global_25 = read_u32(platform::rel(0x807F_9AC4usize));
    let global_26 = read_u32(platform::rel(0x807F_9AC8usize));
    let global_27 = read_u32(platform::rel(0x807F_9ACCusize));
    write_u32(stack + 8, global_19);
    write_u32(stack + 0xC, global_20);
    write_u32(stack + 0x10, global_21);
    write_u32(stack + 0x14, global_22);
    write_u32(stack + 0x18, global_23);
    write_u32(stack + 0x1C, global_24);
    write_u32(stack + 0x20, global_25);
    write_u32(stack + 0x24, global_26);
    write_u32(stack + 0x28, global_27);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_D248u32), platform::rel(0x807F_9B08u32), platform::rel(0x807F_9AC4u32), global_26, global_25, global_24, global_23, global_22);
    let local_28 = read_u32(stack + 0x20);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_1c = read_u32(stack + 0x14);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_10 = read_u32(stack + 8);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    write_u32(platform::rel(0x8082_D248usize), platform::rel(0x807F_9B28u32));
    write_u32(platform::rel(0x8082_D254usize), local_28);
    write_u32(platform::rel(0x8082_D258usize), local_2c);
    write_u32(platform::rel(0x8082_D25Cusize), local_30);
    write_u32(platform::rel(0x8082_D260usize), local_1c);
    write_u32(platform::rel(0x8082_D264usize), local_20);
    write_u32(platform::rel(0x8082_D268usize), local_24);
    write_u32(platform::rel(0x8082_D26Cusize), local_10);
    write_u32(platform::rel(0x8082_D270usize), local_14);
    write_u32(platform::rel(0x8082_D274usize), local_18);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8082_D248u32), platform::rel(0x806C_A820u32), platform::rel(0x8082_D238u32), local_14, local_10, local_24, local_20, local_1c);
    let global_28 = u32::from(read_u8(platform::rel(0x8082_D278usize)));
    let chosen: u32;
    if (global_28 as i8 as u32) == 0 {
        let global_29 = read_f32(platform::rel(0x807C_B230usize));
        let global_30 = read_f32(platform::rel(0x807C_B234usize));
        write_f32(stack, global_29);
        write_f32(stack + 4, global_30);
        write_f32(platform::rel(0x807F_996Cusize), global_29);
        write_f32(platform::rel(0x807F_9970usize), global_30);
        write_u8(platform::rel(0x8082_D278usize), 1);
        chosen = platform::rel(0x807F_996Cu32);
    } else {
        chosen = result_6;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806CA880` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806ca880(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806CA910` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806ca910(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806CB400` (`d_basesNP`), 388 bytes.
pub unsafe fn step_through_806cae40_806cb400(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_B248usize));
    let global_2 = read_f32(platform::rel(0x807C_B2B8usize));
    let global_3 = read_f32(platform::rel(0x807C_B2BCusize));
    let field_4 = read_u32(this + 4);
    let global_4 = read_f32(platform::rel(0x807C_B2C0usize));
    let global_5 = read_f32(platform::rel(0x807C_B2C4usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, global_3);
    write_f32(this + 0x318, global_4);
    write_f32(this + 0x31C, global_5);
    let chosen: u32;
    if (field_4 >> 8) & 3 >= 3 {
        chosen = 2;
    } else {
        chosen = (field_4 >> 8) & 3;
    }
    write_u8(this + 0x54C, ((field_4 >> 12) & 1) as u8);
    write_u32(this + 0x548, chosen.wrapping_mul(0x1C).wrapping_add(platform::rel(0x807C_B264u32)));
    let chosen_2: f32;
    if (field_4 >> 12) & 1 != 0 {
        let global_6 = read_f32(platform::rel(0x807C_B2C8usize));
        let field_b4 = read_f32(this + 0xB4);
        write_f32(this + 0x544, fsubs(f64::from(global_6), f64::from(field_b4)));
        chosen_2 = fsubs(f64::from(global_6), f64::from(field_b4));
    } else {
        let global_7 = read_f32(platform::rel(0x807C_B2B8usize));
        write_f32(this + 0x544, global_7);
        chosen_2 = global_4;
    }
    let method_call = platform::guest_fn!(platform::rel(0x806C_AE40usize), fn(u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, chosen.wrapping_mul(0x1C).wrapping_add(platform::rel(0x807C_B264u32)), (field_4 >> 12) & 1, chosen_2, global_3, global_2, global);
    write_u32(this + 0x40C, 0);
    write_u8(this + 0x54D, field_4 as u8);
    let result_2 = call2(platform::rel(0x806C_B270usize), this as u32, field_4 & 0xFF);
    if result_2 == 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x18) as usize;
        call2(method, (this + 0x394) as u32, platform::rel(0x8082_D290u32));
    }
    write_u32(stack, 0x80);
    let method_call = platform::guest_fn!(0x800D_F860, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call((this + 0x470) as u32, 0x40, 0x20, 2, 0x800, 0, 0, 8);
    let global_8 = read_f32(platform::rel(0x807C_B2B8usize));
    let field_7f834d84 = read_f32(chosen.wrapping_mul(0x1C).wrapping_add(platform::rel(0x807C_B27Cu32)) as usize);
    let global_9 = u32::from(read_u8(0x8042_9D28));
    write_u8(this + 0x45A, global_9 as u8);
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    let method_call = platform::guest_fn!(0x800D_B180, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x410) as u32, this as u32, field_104, 1, 0, global_8, global_8, global_8, field_7f834d84, -field_7f834d84);
    write_u32(this + 0x44C, 4);
    call1(0x800D_AE80, (this + 0x410) as u32);
    1
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806CB590` (`d_basesNP`), 244 bytes.
pub unsafe fn step_through_80064f50_806cb590(this: usize) -> u32 {
    let result = call2(0x8006_4F50, this as u32, 0);
    if result == 0 {
        let field_40c = read_u32(this + 0x40C);
        write_u16(this + 0x47E, 0x100);
        write_u16(this + 0x474, 0xC);
        write_u16(this + 0x476, 1);
        write_u16(this + 0x47A, 0x20);
        write_u16(this + 0x47C, 0x10);
        if field_40c != 0 {
            let result_2 = call4(platform::rel(0x806C_B210usize), this as u32, 1, 0xC, 0x100);
            if result_2 != 0 {
                let object_394 = read_u32(this + 0x394) as usize;
                let method = read_u32(object_394 + 0x10) as usize;
                call1(method, (this + 0x394) as u32);
                let result_4 = call1(platform::rel(0x806C_B2F0usize), this as u32);
                let field_54e = u32::from(read_u8(this + 0x54E));
                if result_4 != field_54e {
                    let field_47e = read_u16(this + 0x47E) as i16 as u32;
                    write_u16(this + 0x470, field_47e as u16);
                }
                write_u8(this + 0x54E, result_4 as u8);
                call1(0x800D_F890, (this + 0x470) as u32);
                let field_104 = read_u16(this + 0x104) as i16 as u32;
                write_u16(this + 0x450, field_104 as u16);
                let object_410 = read_u32(this + 0x410) as usize;
                let method_2 = read_u32(object_410 + 0xC) as usize;
                call1(method_2, (this + 0x410) as u32);
                return 1;
            }
            call2(0x8006_4D10, this as u32, 1);
        } else {
            let object_394_2 = read_u32(this + 0x394) as usize;
            let method_3 = read_u32(object_394_2 + 0x10) as usize;
            call4(method_3, (this + 0x394) as u32, 1, 0xC, 0x100);
            let result_9 = call1(platform::rel(0x806C_B2F0usize), this as u32);
            let field_54e_2 = u32::from(read_u8(this + 0x54E));
            if result_9 != field_54e_2 {
                let field_47e_2 = read_u16(this + 0x47E) as i16 as u32;
                write_u16(this + 0x470, field_47e_2 as u16);
            }
            write_u8(this + 0x54E, result_9 as u8);
            call1(0x800D_F890, (this + 0x470) as u32);
            let field_104_2 = read_u16(this + 0x104) as i16 as u32;
            write_u16(this + 0x450, field_104_2 as u16);
            let object_410_2 = read_u32(this + 0x410) as usize;
            let method_4 = read_u32(object_410_2 + 0xC) as usize;
            call1(method_4, (this + 0x410) as u32);
        }
    }
    1
}

/// Calls `0x800DAED0`.
///
/// # Original (untabled)
/// - Address: `0x806CB7F0` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_800daed0_806cb7f0(arg3: u32) -> u32 {
    call1(0x800D_AED0, arg3.wrapping_add(0x410));
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806CB820` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806cb820() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806CB830` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806cb830() {
}

/// Calls `0x806CB270`.
///
/// # Original (untabled)
/// - Address: `0x806CB840` (`d_basesNP`), 8 bytes.
pub unsafe fn call_806cb270_806cb840(this: usize) -> u32 {
    let field_54d = u32::from(read_u8(this + 0x54D));
    let result = call2(platform::rel(0x806C_B270usize), this as u32, field_54d);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806CB850` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806cb850() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806CB860` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806cb860() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806CB870` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806cb870() {
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806CB880` (`d_basesNP`), 168 bytes.
pub unsafe fn step_through_802dca98_806cb880(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x484), platform::rel(0x806C_AA70u32), 0x5C, 2);
        if arg3.wrapping_add(0x410) != 0 {
            call2(0x800D_AE00, arg3.wrapping_add(0x410), 0);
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
/// - Address: `0x806CB930` (`d_basesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_806cb930() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_9CF0usize));
    let global_2 = read_u32(platform::rel(0x807F_9CF4usize));
    let global_3 = read_u32(platform::rel(0x807F_9CF8usize));
    let global_4 = read_u32(platform::rel(0x807F_9CFCusize));
    let global_5 = read_u32(platform::rel(0x807F_9D00usize));
    let global_6 = read_u32(platform::rel(0x807F_9D04usize));
    let global_7 = read_u32(platform::rel(0x807F_9D08usize));
    let global_8 = read_u32(platform::rel(0x807F_9D0Cusize));
    let global_9 = read_u32(platform::rel(0x807F_9D10usize));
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
    method_call(platform::rel(0x8082_D290u32), platform::rel(0x807F_9D38u32), platform::rel(0x807F_9D08u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_D290usize), platform::rel(0x807F_9D78u32));
    write_u32(platform::rel(0x8082_D29Cusize), local_44);
    write_u32(platform::rel(0x8082_D2A0usize), local_48);
    write_u32(platform::rel(0x8082_D2A4usize), local_4c);
    write_u32(platform::rel(0x8082_D2A8usize), local_38);
    write_u32(platform::rel(0x8082_D2ACusize), local_3c);
    write_u32(platform::rel(0x8082_D2B0usize), local_40);
    write_u32(platform::rel(0x8082_D2B4usize), local_2c);
    write_u32(platform::rel(0x8082_D2B8usize), local_30);
    write_u32(platform::rel(0x8082_D2BCusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_D290u32), platform::rel(0x806C_BAF0u32), platform::rel(0x8082_D280u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x807F_9D14usize));
    let global_11 = read_u32(platform::rel(0x807F_9D18usize));
    let global_12 = read_u32(platform::rel(0x807F_9D1Cusize));
    let global_13 = read_u32(platform::rel(0x807F_9D20usize));
    let global_14 = read_u32(platform::rel(0x807F_9D24usize));
    let global_15 = read_u32(platform::rel(0x807F_9D28usize));
    let global_16 = read_u32(platform::rel(0x807F_9D2Cusize));
    let global_17 = read_u32(platform::rel(0x807F_9D30usize));
    let global_18 = read_u32(platform::rel(0x807F_9D34usize));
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
    method_call(platform::rel(0x8082_D2D0u32), platform::rel(0x807F_9D58u32), platform::rel(0x807F_9D2Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_D2D0usize), platform::rel(0x807F_9D78u32));
    write_u32(platform::rel(0x8082_D2DCusize), local_20);
    write_u32(platform::rel(0x8082_D2E0usize), local_24);
    write_u32(platform::rel(0x8082_D2E4usize), local_28);
    write_u32(platform::rel(0x8082_D2E8usize), local_14);
    write_u32(platform::rel(0x8082_D2ECusize), local_18);
    write_u32(platform::rel(0x8082_D2F0usize), local_1c);
    write_u32(platform::rel(0x8082_D2F4usize), global_10);
    write_u32(platform::rel(0x8082_D2F8usize), local_c);
    write_u32(platform::rel(0x8082_D2FCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8082_D2D0u32), platform::rel(0x806C_BAF0u32), platform::rel(0x8082_D2C0u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806CBB50` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806cbb50(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806CBBE0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806cbbe0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806CBD90` (`d_basesNP`), 168 bytes.
pub unsafe fn step_through_806cbce0_806cbd90(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_B2D0usize));
    write_f32(this + 0xB4, global);
    call1(platform::rel(0x806C_BCE0usize), this as u32);
    let global_2 = read_f32(platform::rel(0x807C_B2D4usize));
    let global_3 = read_f32(platform::rel(0x807C_B2D8usize));
    let global_4 = read_f32(platform::rel(0x807C_B2DCusize));
    write_f32(this + 0xDC, global_2);
    let field_ac = read_f32(this + 0xAC);
    write_f32(this + 0xE0, global_2);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(this + 0xE4, global_2);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x320, global_3);
    write_f32(this + 0x324, global_3);
    write_f32(this + 0x318, global_4);
    write_f32(this + 0x31C, global_4);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_ac, field_b0, field_b4, global_3);
    call2(0x8016_A170, (this + 0x3B4) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x3B4) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x3B4) as u32, 0);
    1
}

/// Calls `0x80064F50`.
///
/// # Original (untabled)
/// - Address: `0x806CBE40` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_80064f50_806cbe40(arg3: u32) -> u32 {
    call2(0x8006_4F50, arg3, 0);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806CBE70` (`d_basesNP`), 80 bytes.
pub unsafe fn step_through_8016a0f0_806cbe70(this: usize) -> u32 {
    call3(0x8016_A0F0, (this + 0x3B4) as u32, 2, 1);
    let object_3b4 = read_u32(this + 0x3B4) as usize;
    let method = read_u32(object_3b4 + 0x14) as usize;
    call1(method, (this + 0x3B4) as u32);
    1
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x806CBF40` (`d_basesNP`), 76 bytes.
pub unsafe fn create_806cbf40() -> u32 {
    let result = call1(0x8016_28C0, 0x398);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807F_9ED4u32));
    }
    result
}

/// Returns 2.
///
/// # Original (untabled)
/// - Address: `0x806CBF90` (`d_basesNP`), 8 bytes.
pub unsafe fn return_2_806cbf90() -> u32 {
    2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806CBFA0` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800642b0_806cbfa0(arg3: u32, arg4: u32) {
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
/// - Address: `0x806CC000` (`d_basesNP`), 164 bytes.
pub unsafe fn create_806cc000() -> u32 {
    let result = call1(0x8016_28C0, 0x680);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u8(result.wrapping_add(0x3D0) as usize, 0);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807F_9FB4u32));
        call1(0x8006_9020, result.wrapping_add(0x3D4));
        write_u32(result.wrapping_add(0x3F0) as usize, 0);
        call5(0x802D_C9A0, result.wrapping_add(0x3F4), 0x8016_9CD0, 0x8016_9D20, 0x40, 3);
        call1(0x800D_B130, result.wrapping_add(0x508));
        call1(0x800C_0D70, result.wrapping_add(0x568));
    }
    result
}

/// Runs 16 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806CC0B0` (`d_basesNP`), 712 bytes.
pub unsafe fn step_through_800437d0_806cc0b0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    call2(0x8004_37D0, (this + 0xDC) as u32, (this + 0xB4) as u32);
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x678, (field_4 >> 8) & 0xF);
    if field_4 & 0xF == 0 {
        write_u32(this + 0x66C, 4);
    } else {
        write_u32(this + 0x66C, field_4 & 0xF);
    }
    let field_66c = read_u32(this + 0x66C);
    let global = read_f32(platform::rel(0x807C_B2E8usize));
    write_u32(stack + 0x14, field_66c ^ 0x8000_0000);
    let global_2 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_B2F0usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_B2F0usize) + 4)));
    write_u32(stack + 0x10, 0x4330_0000);
    let global_3 = read_f32(platform::rel(0x807C_B2E0usize));
    let local_18 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    write_f32(stack + 4, global);
    let global_4 = read_f32(platform::rel(0x807C_B2E4usize));
    write_f32(stack + 8, global);
    write_f32(this + 0x670, (f64::from(global_3) * f64::from(fsubs(local_18, global_2))) as f32);
    write_f32(stack, (f64::from(-((f64::from(global_3) * f64::from(fsubs(local_18, global_2))) as f32)) * f64::from(global_4)) as f32);
    let chosen: u32;
    if (field_4 >> 12) & 0xF != 0 {
        chosen = 1;
    } else {
        chosen = 0;
    }
    let field_66c_2 = read_u32(this + 0x66C);
    let local_8 = read_f32(stack);
    let local_c = read_f32(stack + 4);
    let local_10 = read_f32(stack + 8);
    write_u32(this + 0x500, field_66c_2);
    write_f32(this + 0x4CC, local_8);
    write_f32(this + 0x4D0, local_c);
    write_f32(this + 0x4D4, local_10);
    write_u32(this + 0x504, chosen);
    write_u16(this + 0x4F0, 0);
    write_u16(this + 0x4F2, 0);
    write_u16(this + 0x4F4, 0);
    let method_call = platform::guest_fn!(0x800C_06C0, fn(u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x3D4) as u32, field_66c_2, chosen, local_c, local_8, fsubs(local_18, global_2), global_2 as f32);
    call1(0x800B_FE70, (this + 0x654) as u32);
    let field_66c_3 = read_u32(this + 0x66C);
    let global_5 = read_f32(platform::rel(0x807C_B2E8usize));
    write_u32(stack + 0x1C, field_66c_3 ^ 0x8000_0000);
    let global_6 = read_f32(0x8042_B7A8);
    write_u32(stack + 0x18, 0x4330_0000);
    let global_7 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_B2F0usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_B2F0usize) + 4)));
    let local_20 = f64::from_bits((u64::from(read_u32(stack + 0x18)) << 32) | u64::from(read_u32(stack + 0x18 + 4)));
    let global_8 = read_f32(platform::rel(0x807C_B2ECusize));
    let field_670 = read_f32(this + 0x670);
    let global_9 = read_f32(platform::rel(0x807C_B2E4usize));
    write_f32(this + 0xDC, (f64::from(global_9) * f64::from(fsubs(local_20, global_7))) as f32);
    let global_10 = u32::from(read_u8(0x8042_9D28));
    write_u8(this + 0x552, global_10 as u8);
    let method_call = platform::guest_fn!(0x800D_B180, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x508) as u32, this as u32, 0, 1, 0, global_5, global_5, global_6, (f64::from(fadds(f64::from(global_8), f64::from(field_670))) * f64::from(global_9)) as f32, (f64::from(-(fadds(f64::from(global_8), f64::from(field_670)))) * f64::from(global_9)) as f32, global_9);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_u32(this + 0x544, 4);
    write_u32(this + 0x674, (field_4 >> 28) & 1);
    write_f32(this + 0x660, field_ac);
    write_f32(this + 0x664, field_b0);
    write_f32(this + 0x668, field_b4);
    if (field_4 >> 28) & 1 != 0 {
        let pointer = read_u32(0x8042_A078) as usize;
        let global_11 = read_u32(0x8042_9D20);
        let field_0 = read_u32(pointer);
        let field_4_2 = read_u32(pointer + 4);
        let global_12 = read_u32(0x8042_9D24);
        if (field_4_2 & global_12) | (field_0 & global_11) != 0 {
            let method_call = platform::guest_fn!(0x800D_AE80, fn(u32, u32, u32, f32, f32) -> u32);
            method_call((this + 0x508) as u32, field_0, field_4_2, field_b0, field_ac);
            call1(0x800B_FFF0, (this + 0x654) as u32);
            if (field_4 >> 20) & 1 != 0 {
                let object_394 = read_u32(this + 0x394) as usize;
                let method = read_u32(object_394 + 0x18) as usize;
                call2(method, (this + 0x394) as u32, platform::rel(0x8082_D350u32));
                let field_670_2 = read_f32(this + 0x670);
                let method_call = platform::guest_fn!(0x800C_0750, fn(u32, u32, f32) -> u32);
                method_call((this + 0x3D4) as u32, (this + 0xAC) as u32, field_670_2);
                let global_13 = read_f32(platform::rel(0x807C_B2E8usize));
                write_f32(this + 0x320, global_13);
                write_f32(this + 0x324, global_13);
                return 1;
            }
            let object_394_2 = read_u32(this + 0x394) as usize;
            let method_2 = read_u32(object_394_2 + 0x18) as usize;
            call2(method_2, (this + 0x394) as u32, platform::rel(0x8082_D390u32));
            let field_670_3 = read_f32(this + 0x670);
            let method_call = platform::guest_fn!(0x800C_0750, fn(u32, u32, f32) -> u32);
            method_call((this + 0x3D4) as u32, (this + 0xAC) as u32, field_670_3);
            let global_14 = read_f32(platform::rel(0x807C_B2E8usize));
            write_f32(this + 0x320, global_14);
            write_f32(this + 0x324, global_14);
            return 1;
        }
        let object_394_3 = read_u32(this + 0x394) as usize;
        let method_3 = read_u32(object_394_3 + 0x18) as usize;
        let method_call = platform::guest_fn!(method_3, fn(u32, u32, u32, f32, f32) -> u32);
        method_call((this + 0x394) as u32, platform::rel(0x8082_D310u32), field_4_2, field_b0, field_ac);
    } else {
        let method_call = platform::guest_fn!(0x800D_AE80, fn(u32, f32, f32) -> u32);
        method_call((this + 0x508) as u32, field_b0, field_ac);
        call1(0x800B_FFF0, (this + 0x654) as u32);
        if (field_4 >> 20) & 1 != 0 {
            let object_394_4 = read_u32(this + 0x394) as usize;
            let method_4 = read_u32(object_394_4 + 0x18) as usize;
            call2(method_4, (this + 0x394) as u32, platform::rel(0x8082_D350u32));
        } else {
            let object_394_5 = read_u32(this + 0x394) as usize;
            let method_5 = read_u32(object_394_5 + 0x18) as usize;
            call2(method_5, (this + 0x394) as u32, platform::rel(0x8082_D390u32));
        }
    }
    let field_670_4 = read_f32(this + 0x670);
    let method_call = platform::guest_fn!(0x800C_0750, fn(u32, u32, f32) -> u32);
    method_call((this + 0x3D4) as u32, (this + 0xAC) as u32, field_670_4);
    let global_15 = read_f32(platform::rel(0x807C_B2E8usize));
    write_f32(this + 0x320, global_15);
    write_f32(this + 0x324, global_15);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806CC380` (`d_basesNP`), 144 bytes.
pub unsafe fn step_through_800bfe90_806cc380(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(0x800B_FE90, (this + 0x654) as u32);
    let field_670 = read_f32(this + 0x670);
    let method_call = platform::guest_fn!(0x800C_0750, fn(u32, u32, f32) -> u32);
    method_call((this + 0x3D4) as u32, (this + 0xAC) as u32, field_670);
    let field_678 = read_u32(this + 0x678);
    if field_678 != 0 {
        let field_664 = read_f32(this + 0x664);
        let field_b0 = read_f32(this + 0xB0);
        let field_660 = read_f32(this + 0x660);
        let field_ac = read_f32(this + 0xAC);
        write_f32(this + 0x324, fsubs(f64::from(field_664), f64::from(field_b0)));
        write_f32(this + 0x320, fsubs(f64::from(field_660), f64::from(field_ac)));
    }
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls `0x800DAED0`.
///
/// # Original (untabled)
/// - Address: `0x806CC450` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_800daed0_806cc450(arg3: u32) -> u32 {
    call1(0x800D_AED0, arg3.wrapping_add(0x508));
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806CC900` (`d_basesNP`), 104 bytes.
pub unsafe fn step_through_virtual_806cc900(this: usize) -> u32 {
    let field_358 = read_u32(this + 0x358);
    let pointer = read_u32(0x8042_A078) as usize;
    let field_35c = read_u32(this + 0x35C);
    let field_0 = read_u32(pointer);
    let field_4 = read_u32(pointer + 4);
    if (field_4 & field_35c) | (field_0 & field_358) == 0 {
        return this as u32;
    }
    let field_4_2 = read_u32(this + 4);
    if (field_4_2 >> 20) & 1 != 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x18) as usize;
        let result = call4(method, (this + 0x394) as u32, platform::rel(0x8082_D350u32), field_0, field_4);
        return result;
    }
    let object_394_2 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394_2 + 0x18) as usize;
    let result_2 = call4(method_2, (this + 0x394) as u32, platform::rel(0x8082_D390u32), field_0, field_4);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806CC970` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806cc970() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806CC980` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806cc980() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806CCA60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806cca60() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806CCB30` (`d_basesNP`), 276 bytes.
pub unsafe fn step_through_8015f9f0_806ccb30(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x568) != 0 {
            if arg3.wrapping_add(0x5D4) != 0 {
                if arg3.wrapping_add(0x5D4) != 0 {
                    if arg3.wrapping_add(0x614) != 0 {
                        if arg3.wrapping_add(0x614) != 0 {
                            if arg3.wrapping_add(0x62C) != 0 {
                                call2(0x8015_F9F0, arg3.wrapping_add(0x62C), 0);
                            }
                        }
                    }
                    if arg3.wrapping_add(0x5D8) != 0 {
                        if arg3.wrapping_add(0x5D8) != 0 {
                            if arg3.wrapping_add(0x5F0) != 0 {
                                call2(0x8015_F9F0, arg3.wrapping_add(0x5F0), 0);
                            }
                        }
                    }
                }
            }
            call4(0x802D_CA98, arg3.wrapping_add(0x568), platform::rel(0x8060_1D10u32), 8, 7);
        }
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
/// - Address: `0x806CCC50` (`d_basesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_806ccc50() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_A098usize));
    let global_2 = read_u32(platform::rel(0x807F_A09Cusize));
    let global_3 = read_u32(platform::rel(0x807F_A0A0usize));
    let global_4 = read_u32(platform::rel(0x807F_A0A4usize));
    let global_5 = read_u32(platform::rel(0x807F_A0A8usize));
    let global_6 = read_u32(platform::rel(0x807F_A0ACusize));
    let global_7 = read_u32(platform::rel(0x807F_A0B0usize));
    let global_8 = read_u32(platform::rel(0x807F_A0B4usize));
    let global_9 = read_u32(platform::rel(0x807F_A0B8usize));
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
    method_call(platform::rel(0x8082_D310u32), platform::rel(0x807F_A104u32), platform::rel(0x807F_A0B0u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_D310usize), platform::rel(0x807F_A15Cu32));
    write_u32(platform::rel(0x8082_D31Cusize), local_68);
    write_u32(platform::rel(0x8082_D320usize), local_6c);
    write_u32(platform::rel(0x8082_D324usize), local_70);
    write_u32(platform::rel(0x8082_D328usize), local_5c);
    write_u32(platform::rel(0x8082_D32Cusize), local_60);
    write_u32(platform::rel(0x8082_D330usize), local_64);
    write_u32(platform::rel(0x8082_D334usize), local_50);
    write_u32(platform::rel(0x8082_D338usize), local_54);
    write_u32(platform::rel(0x8082_D33Cusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_D310u32), platform::rel(0x806C_CED0u32), platform::rel(0x8082_D300u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x807F_A0BCusize));
    let global_11 = read_u32(platform::rel(0x807F_A0C0usize));
    let global_12 = read_u32(platform::rel(0x807F_A0C4usize));
    let global_13 = read_u32(platform::rel(0x807F_A0C8usize));
    let global_14 = read_u32(platform::rel(0x807F_A0CCusize));
    let global_15 = read_u32(platform::rel(0x807F_A0D0usize));
    let global_16 = read_u32(platform::rel(0x807F_A0D4usize));
    let global_17 = read_u32(platform::rel(0x807F_A0D8usize));
    let global_18 = read_u32(platform::rel(0x807F_A0DCusize));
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
    method_call(platform::rel(0x8082_D350u32), platform::rel(0x807F_A124u32), platform::rel(0x807F_A0D4u32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_D350usize), platform::rel(0x807F_A15Cu32));
    write_u32(platform::rel(0x8082_D35Cusize), local_44);
    write_u32(platform::rel(0x8082_D360usize), local_48);
    write_u32(platform::rel(0x8082_D364usize), local_4c);
    write_u32(platform::rel(0x8082_D368usize), local_38);
    write_u32(platform::rel(0x8082_D36Cusize), local_3c);
    write_u32(platform::rel(0x8082_D370usize), local_40);
    write_u32(platform::rel(0x8082_D374usize), local_2c);
    write_u32(platform::rel(0x8082_D378usize), local_30);
    write_u32(platform::rel(0x8082_D37Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_D350u32), platform::rel(0x806C_CED0u32), platform::rel(0x8082_D340u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x807F_A0E0usize));
    let global_20 = read_u32(platform::rel(0x807F_A0E4usize));
    let global_21 = read_u32(platform::rel(0x807F_A0E8usize));
    let global_22 = read_u32(platform::rel(0x807F_A0ECusize));
    let global_23 = read_u32(platform::rel(0x807F_A0F0usize));
    let global_24 = read_u32(platform::rel(0x807F_A0F4usize));
    let global_25 = read_u32(platform::rel(0x807F_A0F8usize));
    let global_26 = read_u32(platform::rel(0x807F_A0FCusize));
    let global_27 = read_u32(platform::rel(0x807F_A100usize));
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
    method_call(platform::rel(0x8082_D390u32), platform::rel(0x807F_A140u32), platform::rel(0x807F_A0F8u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_D390usize), platform::rel(0x807F_A15Cu32));
    write_u32(platform::rel(0x8082_D39Cusize), local_20);
    write_u32(platform::rel(0x8082_D3A0usize), local_24);
    write_u32(platform::rel(0x8082_D3A4usize), local_28);
    write_u32(platform::rel(0x8082_D3A8usize), local_14);
    write_u32(platform::rel(0x8082_D3ACusize), local_18);
    write_u32(platform::rel(0x8082_D3B0usize), local_1c);
    write_u32(platform::rel(0x8082_D3B4usize), global_19);
    write_u32(platform::rel(0x8082_D3B8usize), local_c);
    write_u32(platform::rel(0x8082_D3BCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8082_D390u32), platform::rel(0x806C_CED0u32), platform::rel(0x8082_D380u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806CCF30` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806ccf30(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806CCFC0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806ccfc0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806CD2E0` (`d_basesNP`), 776 bytes.
pub unsafe fn step_through_800be340_806cd2e0(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4 = read_u32(this + 4);
    write_u32(stack + 0x10, 0x4330_0000);
    write_u32(stack + 0x18, 0x4330_0000);
    let global = read_f32(platform::rel(0x807C_B350usize));
    write_f32(this + 0xB4, global);
    let chosen: u32;
    if (field_4 & 0xF).wrapping_add(1) < 2 {
        chosen = 2;
    } else {
        chosen = (field_4 & 0xF).wrapping_add(1);
    }
    let global_2 = read_f32(platform::rel(0x807C_B350usize));
    let global_3 = read_f32(platform::rel(0x807C_B354usize));
    write_u32(this + 0x99FC, chosen);
    write_u32(this + 0x9A00, 1u32.checked_shl((field_4 >> 12) & 3 & 63).unwrap_or(0));
    write_f32(this + 0x93F4, global_2);
    write_f32(this + 0x93F8, global_3);
    write_u32(this + 0x9A04, 0);
    write_u32(this + 0x9A08, 0);
    let method_call = platform::guest_fn!(0x800B_E340, fn(u32, u32, u32, f32) -> u32);
    method_call((this + 0x3D4) as u32, (this + 0x0001_0000) as u32, (field_4 >> 12) & 3, global_2);
    write_u32(stack + 0x14, chosen);
    let global_4 = read_f32(platform::rel(0x807C_B350usize));
    let local_18 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    let global_5 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_B368usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_B368usize) + 4)));
    write_u32(stack + 0x14, 1u32.checked_shl((field_4 >> 12) & 3 & 63).unwrap_or(0));
    let global_6 = read_f32(platform::rel(0x807C_B358usize));
    let local_18_2 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    write_u32(stack + 0x1C, chosen);
    let local_20 = f64::from_bits((u64::from(read_u32(stack + 0x18)) << 32) | u64::from(read_u32(stack + 0x18 + 4)));
    write_u32(stack + 0x14, 1u32.checked_shl((field_4 >> 12) & 3 & 63).unwrap_or(0));
    let global_7 = read_f32(platform::rel(0x807C_B35Cusize));
    let local_18_3 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    write_u32(stack + 0x1C, chosen);
    let global_8 = read_f32(platform::rel(0x807C_B354usize));
    let local_20_2 = f64::from_bits((u64::from(read_u32(stack + 0x18)) << 32) | u64::from(read_u32(stack + 0x18 + 4)));
    write_u32(stack + 0x14, 1u32.checked_shl((field_4 >> 12) & 3 & 63).unwrap_or(0));
    let local_18_4 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    write_u32(stack + 0x1C, 1u32.checked_shl((field_4 >> 12) & 3 & 63).unwrap_or(0));
    let local_20_3 = f64::from_bits((u64::from(read_u32(stack + 0x18)) << 32) | u64::from(read_u32(stack + 0x18 + 4)));
    let global_9 = read_f32(platform::rel(0x807C_B360usize));
    let global_10 = read_f32(platform::rel(0x807C_B364usize));
    let field_b0 = read_f32(this + 0xB0);
    write_f32(this + 0x9B14, (f64::from(global_7) * f64::from((f64::from(global_6) * f64::from(fsubs(local_18, global_5))) as f32)) as f32);
    write_f32(this + 0x9B20, (f64::from((f64::from(global_6) * f64::from(fsubs(local_20, global_5))) as f32) * f64::from(global_7)) as f32);
    write_f32(this + 0x9B24, global_4);
    write_u32(this + 0x9B28, chosen);
    write_u32(this + 0x9B2C, 1u32.checked_shl((field_4 >> 12) & 3 & 63).unwrap_or(0));
    write_f32(this + 0xDC, (f64::from(global_7) * f64::from(fsubs(local_20_2, global_5))) as f32);
    write_f32(this + 0xE0, (f64::from(global_7) * f64::from(fsubs(local_18_2, global_5))) as f32);
    write_f32(this + 0xE4, global_7);
    write_f32(this + 0xB0, fsubs(f64::from(field_b0), f64::from((f64::from(global_8) * f64::from(fsubs(local_18_3, global_5))) as f32)));
    write_f32(this + 0x9AF0, (f64::from(global_7) * f64::from((f64::from(global_6) * f64::from(fsubs(local_18, global_5))) as f32)) as f32);
    write_f32(this + 0x9AF4, global_4);
    write_f32(this + 0x9AF8, (f64::from(global_7) * f64::from((f64::from(global_6) * f64::from(fsubs(local_18, global_5))) as f32)) as f32);
    write_f32(this + 0x9AFC, (f64::from(global_8) * f64::from(fsubs(local_20_3, global_5))) as f32);
    write_f32(this + 0x9B10, global_4);
    write_f32(this + 0x9B0C, fsubs(f64::from((f64::from(global_6) * f64::from(fsubs(local_18, global_5))) as f32), f64::from(global_9)));
    write_f32(this + 0xD0, (f64::from(global_7) * f64::from((f64::from(global_6) * f64::from(fsubs(local_18, global_5))) as f32)) as f32);
    write_f32(this + 0xD4, global_4);
    write_f32(this + 0xD8, global_4);
    let method_call = platform::guest_fn!(0x8007_FA40, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x9A0C) as u32, this as u32, platform::rel(0x806C_D7F0u32), platform::rel(0x806C_D800u32), platform::rel(0x806C_D810u32), 3, 0, 0, global_10, (f64::from(global_8) * f64::from(fsubs(local_18_4, global_5))) as f32, fsubs(f64::from((f64::from(global_6) * f64::from(fsubs(local_18, global_5))) as f32), f64::from(global_9)), fadds(f64::from(global_10), f64::from(-((f64::from(global_8) * f64::from(fsubs(local_18_4, global_5))) as f32))), (f64::from(global_8) * f64::from(fsubs(local_20_3, global_5))) as f32, fsubs(f64::from(field_b0), f64::from((f64::from(global_8) * f64::from(fsubs(local_18_3, global_5))) as f32)), global_8, (f64::from(global_7) * f64::from(fsubs(local_20_2, global_5))) as f32);
    let global_11 = u32::from(read_u8(0x8042_9D28));
    write_u8(this + 0x9AEA, global_11 as u8);
    write_u32(this + 0x9ADC, 1);
    call1(0x8007_F900, (this + 0x9A0C) as u32);
    write_u8(this + 0x9B35, ((field_4 >> 16) & 1) as u8);
    write_u8(this + 0x348, ((field_4 >> 16) & 1) as u8);
    let chosen_2: f32;
    let chosen_3: f32;
    if (field_4 >> 16) & 1 != 0 {
        write_u32(stack + 0x1C, (field_4 >> 8) & 0xF);
        let global_12 = read_f32(platform::rel(0x807C_B350usize));
        let global_13 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_B368usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_B368usize) + 4)));
        let local_20_4 = f64::from_bits((u64::from(read_u32(stack + 0x18)) << 32) | u64::from(read_u32(stack + 0x18 + 4)));
        write_f32(this + 0x9B08, global_12);
        let global_14 = read_f32(platform::rel(0x807C_B358usize));
        write_f32(this + 0x9B04, (f64::from(global_14) * f64::from(-(fsubs(local_20_4, global_13)))) as f32);
        chosen_2 = fsubs(local_20_4, global_13);
        chosen_3 = global_13 as f32;
    } else {
        write_u32(stack + 0x14, (field_4 >> 8) & 0xF);
        let global_15 = read_f32(platform::rel(0x807C_B350usize));
        let global_16 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_B368usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_B368usize) + 4)));
        let local_18_5 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
        let global_17 = read_f32(platform::rel(0x807C_B358usize));
        write_f32(this + 0x9B04, global_15);
        write_f32(this + 0x9B08, (f64::from(global_17) * f64::from(fsubs(local_18_5, global_16))) as f32);
        chosen_2 = global_16 as f32;
        chosen_3 = global_15;
    }
    let field_7f834cb8 = read_f32(((field_4.rotate_left(10) & 4).wrapping_add(platform::rel(0x807C_B348u32))) as usize);
    let global_18 = read_f32(platform::rel(0x807C_B350usize));
    write_f32(this + 0x9B18, field_7f834cb8);
    write_f32(this + 0x9B1C, global_18);
    write_u8(this + 0x9B34, 0);
    write_u32(this + 0x9B30, (field_4 >> 28) & 1);
    if (field_4 >> 28) & 1 != 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x18) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, u32, f32, f32, f32) -> u32);
        method_call((this + 0x394) as u32, platform::rel(0x8082_D3D0u32), (field_4 >> 28) & 1, field_7f834cb8, chosen_2, chosen_3);
    } else {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394_2 + 0x18) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32, u32, u32, f32, f32, f32) -> u32);
        method_call((this + 0x394) as u32, platform::rel(0x8082_D410u32), (field_4 >> 28) & 1, field_7f834cb8, chosen_2, chosen_3);
    }
    let field_b4 = read_f32(this + 0xB4);
    let field_b0_2 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack, field_ac);
    write_f32(stack + 4, field_b0_2);
    write_f32(stack + 8, field_b4);
    let field_9b10 = read_f32(this + 0x9B10);
    write_f32(stack, fadds(f64::from(field_ac), f64::from(field_9b10)));
    let method_call = platform::guest_fn!(0x800B_E390, fn(u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x3D4) as u32, stack as u32, (this + 0x0001_0000) as u32, field_b0_2, field_ac);
    let global_19 = read_f32(platform::rel(0x807C_B350usize));
    write_f32(this + 0x320, global_19);
    write_f32(this + 0x324, global_19);
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806CD5F0` (`d_basesNP`), 240 bytes.
pub unsafe fn step_through_80064f50_806cd5f0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8006_4F50, this as u32, 0);
    if result == 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x10) as usize;
        call1(method, (this + 0x394) as u32);
        let global = read_f32(platform::rel(0x807C_B364usize));
        let field_9b10 = read_f32(this + 0x9B10);
        let field_9b0c = read_f32(this + 0x9B0C);
        let field_9a90 = read_f32(this + 0x9A90);
        let field_9a98 = read_f32(this + 0x9A98);
        write_f32(stack + 0x1C, field_9a90);
        write_f32(stack + 0x14, field_9a98);
        write_f32(stack + 0x18, fadds(f64::from(global), f64::from(field_9b10)));
        write_f32(stack + 0x10, fadds(f64::from(field_9b10), f64::from(field_9b0c)));
        write_f32(stack + 8, fadds(f64::from(global), f64::from(field_9b10)));
        write_f32(stack + 0xC, field_9a90);
        write_f32(stack, fadds(f64::from(field_9b10), f64::from(field_9b0c)));
        write_f32(stack + 4, field_9a98);
        let method_call = platform::guest_fn!(0x8007_FCC0, fn(u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
        method_call((this + 0x9A0C) as u32, (stack + 8) as u32, stack as u32, 0, fadds(f64::from(global), f64::from(field_9b10)), field_9b10, field_9a90, field_9a98);
        call1(0x8007_FDA0, (this + 0x9A0C) as u32);
        let field_b4 = read_f32(this + 0xB4);
        let field_b0 = read_f32(this + 0xB0);
        let field_ac = read_f32(this + 0xAC);
        write_f32(stack + 0x20, field_ac);
        write_f32(stack + 0x24, field_b0);
        write_f32(stack + 0x28, field_b4);
        let field_9b10_2 = read_f32(this + 0x9B10);
        write_f32(stack + 0x20, fadds(f64::from(field_ac), f64::from(field_9b10_2)));
        let method_call = platform::guest_fn!(0x800B_E390, fn(u32, u32, u32, f32, f32) -> u32);
        method_call((this + 0x3D4) as u32, (stack + 0x20) as u32, (this + 0x0001_0000) as u32, field_b0, field_ac);
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806CD7F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806cd7f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806CD800` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806cd800() {
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x806CD890` (`d_basesNP`), 48 bytes.
pub unsafe fn call_8007f950_806cd890(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_B350usize));
    let field_9b35 = u32::from(read_u8(this + 0x9B35));
    write_u8(this + 0x348, field_9b35 as u8);
    write_u8(this + 0x9B34, 1);
    write_f32(this + 0x9B10, global);
    write_f32(this + 0x9B1C, global);
    let result = call3(0x8007_F950, (this + 0x9A0C) as u32, 1, (this + 0x0001_0000) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806CD8C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806cd8c0() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806CD8D0` (`d_basesNP`), 68 bytes.
pub unsafe fn call_slot_18_806cd8d0(this: usize) -> u32 {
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
    let result = call4(method, (this + 0x394) as u32, platform::rel(0x8082_D410u32), field_0, field_4);
    result
}

/// Calls `0x8007F900`.
///
/// # Original (untabled)
/// - Address: `0x806CD920` (`d_basesNP`), 20 bytes.
pub unsafe fn call_8007f900_806cd920(this: usize) -> u32 {
    write_u8(this + 0x9B34, 0);
    let result = call1(0x8007_F900, (this + 0x9A0C) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806CD940` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806cd940() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806CDA40` (`d_basesNP`), 192 bytes.
pub unsafe fn step_through_8007f810_806cda40(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x9A0C), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x3D4) != 0 {
            call4(0x802D_CA98, arg3.wrapping_add(0x63F4), platform::rel(0x8060_1CD0u32), 0xC, 0x400);
            call4(0x802D_CA98, arg3.wrapping_add(0x3F0), platform::rel(0x806C_D190u32), 0x60, 0x100);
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

/// Calls `0x8000AB50`.
///
/// # Original (untabled)
/// - Address: `0x806CDB00` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_8000ab50_806cdb00(arg3: u32) -> u32 {
    let result = call1(0x8000_AB50, arg3);
    result
}

/// Calls `0x8000AB50`.
///
/// # Original (untabled)
/// - Address: `0x806CDB10` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_8000ab50_806cdb10(arg3: u32) -> u32 {
    let result = call1(0x8000_AB50, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806CDB20` (`d_basesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_806cdb20() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_A2F0usize));
    let global_2 = read_u32(platform::rel(0x807F_A2F4usize));
    let global_3 = read_u32(platform::rel(0x807F_A2F8usize));
    let global_4 = read_u32(platform::rel(0x807F_A2FCusize));
    let global_5 = read_u32(platform::rel(0x807F_A300usize));
    let global_6 = read_u32(platform::rel(0x807F_A304usize));
    let global_7 = read_u32(platform::rel(0x807F_A308usize));
    let global_8 = read_u32(platform::rel(0x807F_A30Cusize));
    let global_9 = read_u32(platform::rel(0x807F_A310usize));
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
    method_call(platform::rel(0x8082_D3D0u32), platform::rel(0x807F_A338u32), platform::rel(0x807F_A308u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_D3D0usize), platform::rel(0x807F_A380u32));
    write_u32(platform::rel(0x8082_D3DCusize), local_44);
    write_u32(platform::rel(0x8082_D3E0usize), local_48);
    write_u32(platform::rel(0x8082_D3E4usize), local_4c);
    write_u32(platform::rel(0x8082_D3E8usize), local_38);
    write_u32(platform::rel(0x8082_D3ECusize), local_3c);
    write_u32(platform::rel(0x8082_D3F0usize), local_40);
    write_u32(platform::rel(0x8082_D3F4usize), local_2c);
    write_u32(platform::rel(0x8082_D3F8usize), local_30);
    write_u32(platform::rel(0x8082_D3FCusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_D3D0u32), platform::rel(0x806C_DCE0u32), platform::rel(0x8082_D3C0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x807F_A314usize));
    let global_11 = read_u32(platform::rel(0x807F_A318usize));
    let global_12 = read_u32(platform::rel(0x807F_A31Cusize));
    let global_13 = read_u32(platform::rel(0x807F_A320usize));
    let global_14 = read_u32(platform::rel(0x807F_A324usize));
    let global_15 = read_u32(platform::rel(0x807F_A328usize));
    let global_16 = read_u32(platform::rel(0x807F_A32Cusize));
    let global_17 = read_u32(platform::rel(0x807F_A330usize));
    let global_18 = read_u32(platform::rel(0x807F_A334usize));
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
    method_call(platform::rel(0x8082_D410u32), platform::rel(0x807F_A35Cu32), platform::rel(0x807F_A32Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_D410usize), platform::rel(0x807F_A380u32));
    write_u32(platform::rel(0x8082_D41Cusize), local_20);
    write_u32(platform::rel(0x8082_D420usize), local_24);
    write_u32(platform::rel(0x8082_D424usize), local_28);
    write_u32(platform::rel(0x8082_D428usize), local_14);
    write_u32(platform::rel(0x8082_D42Cusize), local_18);
    write_u32(platform::rel(0x8082_D430usize), local_1c);
    write_u32(platform::rel(0x8082_D434usize), global_10);
    write_u32(platform::rel(0x8082_D438usize), local_c);
    write_u32(platform::rel(0x8082_D43Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8082_D410u32), platform::rel(0x806C_DCE0u32), platform::rel(0x8082_D400u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806CDD40` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806cdd40(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806CDDD0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806cddd0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806CDF30` (`d_basesNP`), 740 bytes.
pub unsafe fn step_through_8007fa40_806cdf30(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_B3A0usize));
    let field_4 = read_u32(this + 4);
    write_u32(stack, 0x4330_0000);
    write_u32(stack + 8, 0x4330_0000);
    write_f32(this + 0xB4, global);
    let chosen: u32;
    if (field_4 & 7).wrapping_add(1) < 2 {
        chosen = 2;
    } else {
        chosen = (field_4 & 7).wrapping_add(1);
    }
    write_u32(stack + 4, chosen << 4);
    let global_2 = read_f32(platform::rel(0x807C_B3A0usize));
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    write_u32(stack + 4, 1u32.checked_shl((field_4 >> 12) & 3 & 63).unwrap_or(0));
    let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_B3C0usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_B3C0usize) + 4)));
    write_u32(stack + 0xC, 1u32.checked_shl((field_4 >> 12) & 3 & 63).unwrap_or(0));
    let local_8_2 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    let global_4 = read_f32(platform::rel(0x807C_B3A8usize));
    let global_5 = read_f32(platform::rel(0x807C_B3A4usize));
    let field_b0 = read_f32(this + 0xB0);
    let global_6 = read_f32(platform::rel(0x807C_B3B0usize));
    let global_7 = read_f32(platform::rel(0x807C_B3ACusize));
    write_u32(this + 0x9B0C, chosen);
    write_u32(this + 0x9B10, 1u32.checked_shl((field_4 >> 12) & 3 & 63).unwrap_or(0));
    write_f32(this + 0x9B04, (f64::from(fsubs(local_8, global_3)) * f64::from(global_5)) as f32);
    write_f32(this + 0xB0, fsubs(f64::from(field_b0), f64::from((f64::from(global_4) * f64::from(fsubs(local_10, global_3))) as f32)));
    write_f32(this + 0xD0, (f64::from(fsubs(local_8, global_3)) * f64::from(global_5)) as f32);
    write_f32(this + 0xD4, global_2);
    write_f32(this + 0xD8, global_2);
    let method_call = platform::guest_fn!(0x8007_FA40, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x9A10) as u32, this as u32, platform::rel(0x806C_E310u32), platform::rel(0x806C_E350u32), platform::rel(0x806C_E390u32), 3, 0, 0, global_7, (f64::from(global_4) * f64::from(fsubs(local_8_2, global_3))) as f32, fsubs(f64::from(fsubs(local_8, global_3)), f64::from(global_6)), fadds(f64::from(global_7), f64::from(-((f64::from(global_4) * f64::from(fsubs(local_8_2, global_3))) as f32))), global_2, fsubs(f64::from(field_b0), f64::from((f64::from(global_4) * f64::from(fsubs(local_10, global_3))) as f32)), (f64::from(fsubs(local_8, global_3)) * f64::from(global_5)) as f32, fsubs(local_8, global_3));
    let global_8 = u32::from(read_u8(0x8042_9D28));
    write_u8(this + 0x9AEE, global_8 as u8);
    call1(0x8007_F900, (this + 0x9A10) as u32);
    let field_9b10 = read_u32(this + 0x9B10);
    let field_9b0c = read_u32(this + 0x9B0C);
    let global_9 = read_f32(platform::rel(0x807C_B3A0usize));
    let global_10 = read_f32(platform::rel(0x807C_B3A8usize));
    write_u32(this + 0x99FC, field_9b0c);
    write_u32(this + 0x9A00, field_9b10);
    write_f32(this + 0x93F4, global_9);
    write_f32(this + 0x93F8, global_10);
    write_u32(this + 0x9A04, 0);
    write_u32(this + 0x9A08, 0);
    let method_call = platform::guest_fn!(0x800B_E340, fn(u32, u32, u32, u32, f32) -> u32);
    method_call((this + 0x3D4) as u32, field_9b0c, (this + 0x0001_0000) as u32, field_9b10, global_9);
    let field_9b10_2 = read_u32(this + 0x9B10);
    write_u32(stack + 0xC, field_9b10_2);
    let field_9b0c_2 = read_u32(this + 0x9B0C);
    write_u32(stack + 4, field_9b0c_2);
    let local_10_2 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    let global_11 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_B3C0usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_B3C0usize) + 4)));
    let local_8_3 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    let global_12 = read_f32(platform::rel(0x807C_B3A4usize));
    write_u32(stack + 0xC, ((field_4.rotate_left(29) & 0x1E0).wrapping_add(0x80)) ^ 0x8000_0000);
    let global_13 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_B3C8usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_B3C8usize) + 4)));
    let global_14 = read_f32(platform::rel(0x807C_B3A0usize));
    let local_10_3 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    let field_b0_2 = read_f32(this + 0xB0);
    let global_15 = read_f32(platform::rel(0x807C_B3B4usize));
    write_f32(this + 0xDC, (f64::from(global_12) * f64::from(fsubs(local_8_3, global_11))) as f32);
    write_f32(this + 0xE0, (f64::from(global_12) * f64::from(fsubs(local_10_2, global_11))) as f32);
    write_f32(this + 0xE4, global_12);
    write_f32(this + 0x9AFC, field_b0_2);
    write_f32(this + 0x320, global_14);
    write_f32(this + 0x324, global_14);
    write_f32(this + 0x318, global_15);
    write_f32(this + 0x31C, fsubs(local_10_3, global_13));
    write_u8(this + 0x9B16, ((field_4 >> 16) & 1) as u8);
    write_u8(this + 0x9B15, ((field_4 >> 16) & 1) as u8);
    if (field_4 >> 16) & 1 != 0 {
        let global_16 = read_f32(platform::rel(0x807C_B3B8usize));
        write_f32(this + 0x9AF8, global_14);
        write_u32(stack + 4, ((0u32.wrapping_sub((field_4 >> 8) & 0xF)) << 16) ^ 0x8000_0000);
        let local_8_4 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
        write_f32(this + 0x9AF4, (f64::from(fsubs(local_8_4, global_13)) / f64::from(global_16)) as f32);
    } else {
        let global_17 = read_f32(platform::rel(0x807C_B3B8usize));
        write_u32(stack + 0xC, (((field_4 >> 8) & 0xF) << 16) ^ 0x8000_0000);
        let local_10_4 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
        write_f32(this + 0x9AF4, global_14);
        write_f32(this + 0x9AF8, (f64::from(fsubs(local_10_4, global_13)) / f64::from(global_17)) as f32);
    }
    let field_9af4 = read_f32(this + 0x9AF4);
    let field_b0_3 = read_f32(this + 0xB0);
    let field_9af8 = read_f32(this + 0x9AF8);
    let field_7f834c68 = read_f32(((field_4.rotate_left(10) & 4).wrapping_add(platform::rel(0x807C_B398u32))) as usize);
    write_f32(this + 0x9B00, field_7f834c68);
    write_f32(this + 0x9AF4, fadds(f64::from(field_9af4), f64::from(field_b0_3)));
    write_f32(this + 0x9AF8, fadds(f64::from(field_9af8), f64::from(field_b0_3)));
    write_u32(this + 0x9B08, (field_4 >> 28) & 1);
    if (field_4 >> 28) & 1 != 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x18) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
        method_call((this + 0x394) as u32, platform::rel(0x8082_D450u32), (field_4 >> 28) & 1, fadds(f64::from(field_9af8), f64::from(field_b0_3)), fadds(f64::from(field_9af4), f64::from(field_b0_3)), field_b0_3, field_b0_2, global_12, (f64::from(global_12) * f64::from(fsubs(local_8_3, global_11))) as f32, (f64::from(global_12) * f64::from(fsubs(local_10_2, global_11))) as f32);
    } else {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394_2 + 0x18) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32, u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
        method_call((this + 0x394) as u32, platform::rel(0x8082_D490u32), (field_4 >> 28) & 1, fadds(f64::from(field_9af8), f64::from(field_b0_3)), fadds(f64::from(field_9af4), f64::from(field_b0_3)), field_b0_3, field_b0_2, global_12, (f64::from(global_12) * f64::from(fsubs(local_8_3, global_11))) as f32, (f64::from(global_12) * f64::from(fsubs(local_10_2, global_11))) as f32);
    }
    call2(0x800B_E390, (this + 0x3D4) as u32, (this + 0xAC) as u32);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806CE220` (`d_basesNP`), 112 bytes.
pub unsafe fn step_through_80064f50_806ce220(this: usize) -> u32 {
    let result = call2(0x8006_4F50, this as u32, 0);
    if result == 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x10) as usize;
        call1(method, (this + 0x394) as u32);
        call1(0x8007_FDA0, (this + 0x9A10) as u32);
        call2(0x800B_E390, (this + 0x3D4) as u32, (this + 0xAC) as u32);
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806CE390` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806ce390() {
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x806CE3A0` (`d_basesNP`), 40 bytes.
pub unsafe fn call_8007f950_806ce3a0(this: usize) -> u32 {
    let field_9afc = read_f32(this + 0x9AFC);
    let field_9b16 = u32::from(read_u8(this + 0x9B16));
    write_f32(this + 0xB0, field_9afc);
    write_u8(this + 0x9B14, 1);
    write_u8(this + 0x9B15, field_9b16 as u8);
    let result = call3(0x8007_F950, (this + 0x9A10) as u32, (this + 0x0001_0000) as u32, 1);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806CE3D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806ce3d0() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806CE3E0` (`d_basesNP`), 68 bytes.
pub unsafe fn call_slot_18_806ce3e0(this: usize) -> u32 {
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
    let result = call4(method, (this + 0x394) as u32, platform::rel(0x8082_D490u32), field_0, field_4);
    result
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x806CE490` (`d_basesNP`), 24 bytes.
pub unsafe fn copy_into_e8_806ce490(this: usize) {
    let global = read_f32(platform::rel(0x807C_B3A0usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806CE880` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806ce880(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806CE910` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806ce910(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806CEDE0` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_806cfd00_806cede0(this: usize) -> u32 {
    let field_65a = u32::from(read_u16(this + 0x65A));
    if field_65a != 0 {
        write_u16(this + 0x65A, field_65a.wrapping_sub(1) as u16);
    }
    let field_64c = read_u32(this + 0x64C);
    if field_64c != 0 {
        write_u32(this + 0x64C, field_64c.wrapping_sub(1));
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call2(method, (this + 0x394) as u32, field_64c);
    call1(platform::rel(0x806C_FD00usize), this as u32);
    call1(platform::rel(0x806C_F700usize), this as u32);
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    write_u16(this + 0x5E6, 0x80);
    write_u16(this + 0x5DC, 0x10);
    write_u16(this + 0x5DE, 1);
    write_u16(this + 0x5E2, 0x20);
    write_u16(this + 0x5E4, 0x10);
    write_u16(this + 0x410, field_104 as u16);
    let object_3d0 = read_u32(this + 0x3D0) as usize;
    let method_2 = read_u32(object_3d0 + 0xC) as usize;
    call4(method_2, (this + 0x3D0) as u32, 0x20, 1, 0x10);
    call1(platform::rel(0x806C_F350usize), this as u32);
    call1(platform::rel(0x806C_F250usize), this as u32);
    call1(platform::rel(0x806C_EFC0usize), this as u32);
    call1(platform::rel(0x806C_F060usize), this as u32);
    call1(platform::rel(0x806C_F160usize), this as u32);
    1
}

/// Calls `0x80064540`.
///
/// # Original (untabled)
/// - Address: `0x806CEEC0` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_80064540_806ceec0(arg3: u32) -> u32 {
    call1(0x8006_4540, arg3);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806CEEF0` (`d_basesNP`), 104 bytes.
pub unsafe fn step_through_virtual_806ceef0(this: usize) -> u32 {
    let object_488 = read_u32(this + 0x488) as usize;
    let method = read_u32(object_488 + 0x14) as usize;
    call1(method, (this + 0x488) as u32);
    let object_4c8 = read_u32(this + 0x4C8) as usize;
    let method_2 = read_u32(object_4c8 + 0x14) as usize;
    call1(method_2, (this + 0x4C8) as u32);
    let object_508 = read_u32(this + 0x508) as usize;
    let method_3 = read_u32(object_508 + 0x14) as usize;
    call1(method_3, (this + 0x508) as u32);
    1
}

/// Calls `0x800DAED0`.
///
/// # Original (untabled)
/// - Address: `0x806CEF60` (`d_basesNP`), 68 bytes.
pub unsafe fn call_800daed0_806cef60(this: usize) -> u32 {
    let field_62c = read_u32(this + 0x62C);
    let chosen: u32;
    if field_62c != 0 {
        write_u8(this + 0x662, 1);
        chosen = 0;
    } else {
        call1(0x800D_AED0, (this + 0x3D0) as u32);
        chosen = 1;
    }
    chosen
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x806CEFB0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_806cefb0() -> u32 {
    0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806D0800` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806d0800() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806D0810` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806d0810() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806D08B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806d08b0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806D08C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806d08c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806D0990` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806d0990() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806D09A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806d09a0() {
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806D0FA0` (`d_basesNP`), 204 bytes.
pub unsafe fn step_through_80166a70_806d0fa0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_6A70, arg3.wrapping_add(0x5AC), 0xFFFF_FFFF);
        call2(0x8016_6A70, arg3.wrapping_add(0x580), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x548) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x548), 0);
        }
        call2(0x8016_9D20, arg3.wrapping_add(0x508), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x4C8), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x488), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x468), 0xFFFF_FFFF);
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

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806D1070` (`d_basesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_806d1070() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_A7B0usize));
    let global_2 = read_u32(platform::rel(0x807F_A7B4usize));
    let global_3 = read_u32(platform::rel(0x807F_A7B8usize));
    let global_4 = read_u32(platform::rel(0x807F_A7BCusize));
    let global_5 = read_u32(platform::rel(0x807F_A7C0usize));
    let global_6 = read_u32(platform::rel(0x807F_A7C4usize));
    let global_7 = read_u32(platform::rel(0x807F_A7C8usize));
    let global_8 = read_u32(platform::rel(0x807F_A7CCusize));
    let global_9 = read_u32(platform::rel(0x807F_A7D0usize));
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
    method_call(platform::rel(0x8082_D4D0u32), platform::rel(0x807F_A81Cu32), platform::rel(0x807F_A7C8u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_D4D0usize), platform::rel(0x807F_A88Cu32));
    write_u32(platform::rel(0x8082_D4DCusize), local_68);
    write_u32(platform::rel(0x8082_D4E0usize), local_6c);
    write_u32(platform::rel(0x8082_D4E4usize), local_70);
    write_u32(platform::rel(0x8082_D4E8usize), local_5c);
    write_u32(platform::rel(0x8082_D4ECusize), local_60);
    write_u32(platform::rel(0x8082_D4F0usize), local_64);
    write_u32(platform::rel(0x8082_D4F4usize), local_50);
    write_u32(platform::rel(0x8082_D4F8usize), local_54);
    write_u32(platform::rel(0x8082_D4FCusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_D4D0u32), platform::rel(0x806D_12F0u32), platform::rel(0x8082_D4C0u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x807F_A7D4usize));
    let global_11 = read_u32(platform::rel(0x807F_A7D8usize));
    let global_12 = read_u32(platform::rel(0x807F_A7DCusize));
    let global_13 = read_u32(platform::rel(0x807F_A7E0usize));
    let global_14 = read_u32(platform::rel(0x807F_A7E4usize));
    let global_15 = read_u32(platform::rel(0x807F_A7E8usize));
    let global_16 = read_u32(platform::rel(0x807F_A7ECusize));
    let global_17 = read_u32(platform::rel(0x807F_A7F0usize));
    let global_18 = read_u32(platform::rel(0x807F_A7F4usize));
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
    method_call(platform::rel(0x8082_D510u32), platform::rel(0x807F_A844u32), platform::rel(0x807F_A7ECu32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_D510usize), platform::rel(0x807F_A88Cu32));
    write_u32(platform::rel(0x8082_D51Cusize), local_44);
    write_u32(platform::rel(0x8082_D520usize), local_48);
    write_u32(platform::rel(0x8082_D524usize), local_4c);
    write_u32(platform::rel(0x8082_D528usize), local_38);
    write_u32(platform::rel(0x8082_D52Cusize), local_3c);
    write_u32(platform::rel(0x8082_D530usize), local_40);
    write_u32(platform::rel(0x8082_D534usize), local_2c);
    write_u32(platform::rel(0x8082_D538usize), local_30);
    write_u32(platform::rel(0x8082_D53Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_D510u32), platform::rel(0x806D_12F0u32), platform::rel(0x8082_D500u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x807F_A7F8usize));
    let global_20 = read_u32(platform::rel(0x807F_A7FCusize));
    let global_21 = read_u32(platform::rel(0x807F_A800usize));
    let global_22 = read_u32(platform::rel(0x807F_A804usize));
    let global_23 = read_u32(platform::rel(0x807F_A808usize));
    let global_24 = read_u32(platform::rel(0x807F_A80Cusize));
    let global_25 = read_u32(platform::rel(0x807F_A810usize));
    let global_26 = read_u32(platform::rel(0x807F_A814usize));
    let global_27 = read_u32(platform::rel(0x807F_A818usize));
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
    method_call(platform::rel(0x8082_D550u32), platform::rel(0x807F_A868u32), platform::rel(0x807F_A810u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_D550usize), platform::rel(0x807F_A88Cu32));
    write_u32(platform::rel(0x8082_D55Cusize), local_20);
    write_u32(platform::rel(0x8082_D560usize), local_24);
    write_u32(platform::rel(0x8082_D564usize), local_28);
    write_u32(platform::rel(0x8082_D568usize), local_14);
    write_u32(platform::rel(0x8082_D56Cusize), local_18);
    write_u32(platform::rel(0x8082_D570usize), local_1c);
    write_u32(platform::rel(0x8082_D574usize), global_19);
    write_u32(platform::rel(0x8082_D578usize), local_c);
    write_u32(platform::rel(0x8082_D57Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8082_D550u32), platform::rel(0x806D_12F0u32), platform::rel(0x8082_D540u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806D1350` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806d1350(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806D13E0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806d13e0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806D14C0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806d14c0() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806D14D0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806d14d0() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806D14E0` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800671b0_806d14e0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x806D1540` (`d_basesNP`), 48 bytes.
pub unsafe fn create_806d1540() -> u32 {
    let result = call1(0x8016_28C0, 0x560);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x806D_15A0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806D1800` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_806d1d30_806d1800(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x806D_1D30usize), this as u32);
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    write_u16(this + 0x410, field_104 as u16);
    let global = read_f32(platform::rel(0x807C_B50Cusize));
    write_f32(this + 0x544, global);
    let object_3d0 = read_u32(this + 0x3D0) as usize;
    let method_2 = read_u32(object_3d0 + 0xC) as usize;
    call1(method_2, (this + 0x3D0) as u32);
    call1(platform::rel(0x806D_1A90usize), this as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x806D1890` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_806d1890(this: usize) -> u32 {
    let object_480 = read_u32(this + 0x480) as usize;
    let method = read_u32(object_480 + 0x14) as usize;
    call1(method, (this + 0x480) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806D2380` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806d2380() {
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806D2500` (`d_basesNP`), 168 bytes.
pub unsafe fn step_through_80166a70_806d2500(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_6A70, arg3.wrapping_add(0x4FC), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x4C0) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x4C0), 0);
        }
        call2(0x8016_9D20, arg3.wrapping_add(0x480), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x460), 0xFFFF_FFFF);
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
/// - Address: `0x806D25B0` (`d_basesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_806d25b0() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_AB40usize));
    let global_2 = read_u32(platform::rel(0x807F_AB4Cusize));
    let global_3 = read_u32(platform::rel(0x807F_AB44usize));
    let global_4 = read_u32(platform::rel(0x807F_AB48usize));
    let global_5 = read_u32(platform::rel(0x807F_AB50usize));
    let global_6 = read_u32(platform::rel(0x807F_AB54usize));
    let global_7 = read_u32(platform::rel(0x807F_AB58usize));
    let global_8 = read_u32(platform::rel(0x807F_AB5Cusize));
    let global_9 = read_u32(platform::rel(0x807F_AB60usize));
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
    method_call(platform::rel(0x8082_D590u32), platform::rel(0x807F_AB64u32), platform::rel(0x807F_AB58u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_D590usize), platform::rel(0x807F_AB88u32));
    write_u32(platform::rel(0x8082_D59Cusize), local_20);
    write_u32(platform::rel(0x8082_D5A0usize), local_24);
    write_u32(platform::rel(0x8082_D5A4usize), local_28);
    write_u32(platform::rel(0x8082_D5A8usize), local_14);
    write_u32(platform::rel(0x8082_D5ACusize), local_18);
    write_u32(platform::rel(0x8082_D5B0usize), local_1c);
    write_u32(platform::rel(0x8082_D5B4usize), local_8);
    write_u32(platform::rel(0x8082_D5B8usize), local_c);
    write_u32(platform::rel(0x8082_D5BCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x8082_D590u32), platform::rel(0x806D_26C0u32), platform::rel(0x8082_D580u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806D2720` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806d2720(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806D27B0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806d27b0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806D2980` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_806d2980(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}
