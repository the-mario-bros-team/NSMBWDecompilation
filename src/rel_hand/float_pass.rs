//! Script-translated functions that drop a float passed from one call to the next (or back to
//! the caller), corrected by hand. These replace the `rel_fill` versions.

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{
    call1, call2, call3, call4, call6, fadds, fsubs, read_f32, read_u16, read_u32, read_u8,
    write_f32, write_u16, write_u32, write_u8,
};
use crate::rel_fill::fctiwz;
use crate::runtime::cpp::{ptmf_scall_target, Descriptor};

/// Calls a member function through its pointer-to-member descriptor.
///
/// # Original (untabled)
/// - Address: `0x8075FF40` (`d_basesNP`), 236 bytes.
pub unsafe fn run_member_8075ff40(this: usize) -> u32 {
    let object_258 = read_u32(this + 0x258) as usize;
    let vtable = read_u32(object_258) as usize;
    let method_3 = read_u32(vtable + 0xC) as usize;
    call1(method_3, object_258 as u32);
    let object_258_2 = read_u32(this + 0x258) as usize;
    let field_c_2 = u32::from(read_u8(object_258_2 + 0xC));
    if field_c_2 != 0 {
        let field_1e0 = read_f32(this + 0x1E0);
        let rate =
            platform::guest_fn!(0x8010_2DB0, fn(u32, f32) -> f32)(object_258_2 as u32, field_1e0);
        platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32)((this + 0x1B8) as u32, rate);
    }
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result_4 = call1(platform::rel(0x807A_7F80usize), pointer as u32);
    if result_4 != 0 {
        let result_5 = call1(0x8010_15E0, pointer as u32);
        let object_60 = read_u32(this + 0x60) as usize;
        let field_164 = u32::from(read_u8(pointer + 0x164));
        let method = read_u32(object_60 + 0x60) as usize;
        call3(method, this as u32, result_5, field_164);
    } else {
        let field_1f4 = read_u32(this + 0x1F4);
        let (member, receiver) = ptmf_scall_target(
            this,
            Descriptor::new(
                field_1f4
                    .wrapping_mul(0xC)
                    .wrapping_add(platform::rel(0x807C_ED8Cu32)) as usize,
            ),
        );
        call2(member, receiver as u32, platform::rel(0x807C_ED8Cu32));
    }
    call1(platform::rel(0x8076_03D0usize), this as u32);
    let object_1ac = read_u32(this + 0x1AC) as usize;
    let method_2 = read_u32(object_1ac + 0x1C) as usize;
    call1(method_2, (this + 0x1AC) as u32);
    call1(platform::rel(0x8076_01A0usize), this as u32);
    1
}

/// Calls a member function through its pointer-to-member descriptor.
///
/// # Original (untabled)
/// - Address: `0x80761D10` (`d_basesNP`), 276 bytes.
pub unsafe fn run_member_80761d10(this: usize) -> u32 {
    let object_2dc = read_u32(this + 0x2DC) as usize;
    let vtable = read_u32(object_2dc) as usize;
    let method_2 = read_u32(vtable + 0xC) as usize;
    call1(method_2, object_2dc as u32);
    let global = read_f32(platform::rel(0x807C_EDF4usize));
    let field_2d8 = read_f32(this + 0x2D8);
    let pointer = read_u32(0x8042_A1AC) as usize;
    if global == field_2d8 {
        let object_2dc_2 = read_u32(this + 0x2DC) as usize;
        let field_c_2 = u32::from(read_u8(object_2dc_2 + 0xC));
        if field_c_2 != 0 {
            let field_254 = read_f32(this + 0x254);
            let method_call = platform::guest_fn!(0x8010_2DB0, fn(u32, f32) -> f32);
            let result_2 = method_call(object_2dc_2 as u32, field_254);
            let field_254_2 = read_f32(this + 0x254);
            let field_2dc = read_u32(this + 0x2DC);
            write_f32(
                this + 0x2D8,
                (f64::from(field_254) / f64::from(result_2)) as f32,
            );
            let rate =
                platform::guest_fn!(0x8010_2DB0, fn(u32, f32) -> f32)(field_2dc, field_254_2);
            platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32)((this + 0x22C) as u32, rate);
        }
    }
    let result_5 = call1(0x8010_15E0, pointer as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let field_164 = u32::from(read_u8(pointer + 0x164));
    let method = read_u32(object_60 + 0x60) as usize;
    call3(method, this as u32, result_5, field_164);
    let field_2bc = read_u32(this + 0x2BC);
    let (member, receiver) = ptmf_scall_target(
        this,
        Descriptor::new(
            field_2bc
                .wrapping_mul(0xC)
                .wrapping_add(platform::rel(0x807C_EDF8u32)) as usize,
        ),
    );
    call2(member, receiver as u32, platform::rel(0x807C_EDF8u32));
    call1(platform::rel(0x8076_22A0usize), this as u32);
    call1(platform::rel(0x8076_2000usize), this as u32);
    write_u8(this + 0x2D0, 1);
    call2(
        platform::rel(0x8076_2010usize),
        this as u32,
        (this + 0x1AC) as u32,
    );
    1
}

/// Calls a member function through its pointer-to-member descriptor.
///
/// # Original (untabled)
/// - Address: `0x80779B70` (`d_basesNP`), 236 bytes.
pub unsafe fn run_member_80779b70(this: usize) -> u32 {
    let object_1f8 = read_u32(this + 0x1F8) as usize;
    let vtable = read_u32(object_1f8) as usize;
    let method_3 = read_u32(vtable + 0xC) as usize;
    call1(method_3, object_1f8 as u32);
    let object_1f8_2 = read_u32(this + 0x1F8) as usize;
    let field_c_2 = u32::from(read_u8(object_1f8_2 + 0xC));
    if field_c_2 != 0 {
        let field_1e0 = read_f32(this + 0x1E0);
        let rate =
            platform::guest_fn!(0x8010_2DB0, fn(u32, f32) -> f32)(object_1f8_2 as u32, field_1e0);
        platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32)((this + 0x1B8) as u32, rate);
    }
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result_4 = call1(platform::rel(0x807A_7F80usize), pointer as u32);
    if result_4 != 0 {
        let result_5 = call1(0x8010_15E0, pointer as u32);
        let object_60 = read_u32(this + 0x60) as usize;
        let field_164 = u32::from(read_u8(pointer + 0x164));
        let method = read_u32(object_60 + 0x60) as usize;
        call3(method, this as u32, result_5, field_164);
    } else {
        let field_1f4 = read_u32(this + 0x1F4);
        let (member, receiver) = ptmf_scall_target(
            this,
            Descriptor::new(
                field_1f4
                    .wrapping_mul(0xC)
                    .wrapping_add(platform::rel(0x807C_F5B4u32)) as usize,
            ),
        );
        call2(member, receiver as u32, platform::rel(0x807C_F5B4u32));
    }
    call1(platform::rel(0x8077_A000usize), this as u32);
    let object_1ac = read_u32(this + 0x1AC) as usize;
    let method_2 = read_u32(object_1ac + 0x1C) as usize;
    call1(method_2, (this + 0x1AC) as u32);
    call1(platform::rel(0x8077_9E40usize), this as u32);
    1
}

/// Calls a member function through its pointer-to-member descriptor.
///
/// # Original (untabled)
/// - Address: `0x80787EA0` (`d_basesNP`), 276 bytes.
pub unsafe fn run_member_80787ea0(this: usize) -> u32 {
    let object_428 = read_u32(this + 0x428) as usize;
    let vtable = read_u32(object_428) as usize;
    let method_5 = read_u32(vtable + 0xC) as usize;
    call1(method_5, object_428 as u32);
    let object_428_2 = read_u32(this + 0x428) as usize;
    let field_c_2 = u32::from(read_u8(object_428_2 + 0xC));
    if field_c_2 != 0 {
        let field_20c = read_f32(this + 0x20C);
        let rate =
            platform::guest_fn!(0x8010_2DB0, fn(u32, f32) -> f32)(object_428_2 as u32, field_20c);
        platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32)((this + 0x1E4) as u32, rate);
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xB0) as usize;
        call1(method_2, this as u32);
    }
    let result_5 = call1(platform::rel(0x8078_A270usize), this as u32);
    if result_5 != 0 {
        let field_334 = read_u32(this + 0x334);
        let (member, receiver) = ptmf_scall_target(
            this,
            Descriptor::new(
                field_334
                    .wrapping_mul(0xC)
                    .wrapping_add(platform::rel(0x807C_FA14u32)) as usize,
            ),
        );
        call2(member, receiver as u32, platform::rel(0x807C_FA14u32));
    }
    let field_4 = read_u32(this + 4);
    let pointer = read_u32(0x8042_A1AC) as usize;
    if ((field_4 & 0xFF) as i32) >= 0 {
        if ((field_4 & 0xFF) as i32) <= (4u32 as i32) {
            let result_7 = call1(0x8010_15E0, pointer as u32);
            let object_60_2 = read_u32(this + 0x60) as usize;
            let field_164 = u32::from(read_u8(pointer + 0x164));
            let method_3 = read_u32(object_60_2 + 0x60) as usize;
            call3(method_3, this as u32, result_7, field_164);
        }
    }
    let object_1a4 = read_u32(this + 0x1A4) as usize;
    let method = read_u32(object_1a4 + 0x1C) as usize;
    call1(method, (this + 0x1A4) as u32);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_4 = read_u32(object_60_3 + 0x74) as usize;
    call1(method_4, this as u32);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8078B3E0` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_80102db0_8078b3e0(this: usize) -> u32 {
    let field_474 = read_f32(this + 0x474);
    let field_428 = read_u32(this + 0x428);
    let rate = platform::guest_fn!(0x8010_2DB0, fn(u32, f32) -> f32)(field_428, field_474);
    let result_2 =
        platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32)((this + 0x44C) as u32, rate);
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8078CF60` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_80102db0_8078cf60(this: usize) -> u32 {
    let field_798 = read_f32(this + 0x798);
    let field_6d0 = read_u32(this + 0x6D0);
    let rate = platform::guest_fn!(0x8010_2DB0, fn(u32, f32) -> f32)(field_6d0, field_798);
    let result_2 =
        platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32)((this + 0x770) as u32, rate);
    result_2
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80791080` (`d_basesNP`), 104 bytes.
pub unsafe fn step_through_80102db0_80791080(this: usize) -> u32 {
    let field_72c = read_f32(this + 0x72C);
    let field_6d0 = read_u32(this + 0x6D0);
    let rate = platform::guest_fn!(0x8010_2DB0, fn(u32, f32) -> f32)(field_6d0, field_72c);
    platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32)((this + 0x704) as u32, rate);
    let field_72c_2 = read_f32(this + 0x72C);
    let field_7f8 = read_u32(this + 0x7F8);
    let method_call = platform::guest_fn!(0x8010_38F0, fn(u32, u32, u32, f32) -> u32);
    let result_3 = method_call(
        field_7f8,
        2,
        1,
        (f64::from(field_72c_2) / f64::from(rate)) as f32,
    );
    result_3
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80792EF0` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_80102db0_80792ef0(this: usize) -> u32 {
    let field_798 = read_f32(this + 0x798);
    let field_6d0 = read_u32(this + 0x6D0);
    let rate = platform::guest_fn!(0x8010_2DB0, fn(u32, f32) -> f32)(field_6d0, field_798);
    let result_2 =
        platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32)((this + 0x770) as u32, rate);
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80793C20` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_80102db0_80793c20(this: usize) -> u32 {
    let field_774 = read_f32(this + 0x774);
    let field_6d0 = read_u32(this + 0x6D0);
    let rate = platform::guest_fn!(0x8010_2DB0, fn(u32, f32) -> f32)(field_6d0, field_774);
    let result_2 =
        platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32)((this + 0x74C) as u32, rate);
    result_2
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80769370` (`d_basesNP`), 320 bytes.
pub unsafe fn step_through_8006cc00_80769370(this: usize) -> u32 {
    write_u8(this + 0x1F9, 0);
    call1(0x8006_CC00, this as u32);
    call1(0x8006_CD40, this as u32);
    let field_10c = read_f32(this + 0x10C);
    let result_3 = call1(platform::rel(0x8076_9600usize), this as u32);
    let field_10 = read_f32(result_3.wrapping_add(0x10) as usize);
    let field_1e8 = read_u32(this + 0x1E8);
    write_f32(
        this + 0x10C,
        fadds(f64::from(field_10c), f64::from(field_10)),
    );
    if (field_1e8 as i32) > 0 {
        write_u32(this + 0x1E8, field_1e8.wrapping_sub(1));
    } else {
        let field_1e4 = read_u32(this + 0x1E4);
        if (field_1e4 as i32) < 0 {
            let global = read_u32(0x8042_A26C);
            let result_4 = call6(
                0x8010_3410,
                global,
                0x14,
                (this + 0x1A4) as u32,
                platform::rel(0x8081_61A8u32),
                (this + 0x100) as u32,
                (this + 0xDC) as u32,
            );
            write_u32(this + 0x1E4, result_4);
        }
    }
    call1(platform::rel(0x8076_96D0usize), this as u32);
    let field_1b4 = read_u32(this + 0x1B4);
    let result_6 = platform::guest_fn!(0x801C_1650, fn(u32, u32) -> f32)(
        (this + 0xAC) as u32,
        field_1b4.wrapping_add(0xAC),
    );
    let method_call = platform::guest_fn!(0x802B_E470, fn(f32) -> f32);
    let result_7 = method_call(result_6);
    let global_2 = read_f32(platform::rel(0x8081_6028usize));
    if result_7.abs() > global_2 {
        let method_call = platform::guest_fn!(platform::rel(0x8076_95F0usize), fn(u32, f32) -> u32);
        let result_8 = method_call(this as u32, result_7.abs());
        if result_8 == 0 {
            call1(platform::rel(0x8076_8F50usize), this as u32);
        } else {
            call1(platform::rel(0x8076_9040usize), this as u32);
        }
    }
    let object_200 = read_u32(this + 0x200) as usize;
    let field_d = u32::from(read_u8(object_200 + 0xD));
    if field_d != 0 {
        write_u32(this + 0x1C0, 0);
        let field_1fc = read_u32(this + 0x1FC);
        let global_3 = read_f32(platform::rel(0x807C_EFF4usize));
        let method_call = platform::guest_fn!(0x8010_38F0, fn(u32, u32, u32, f32) -> u32);
        method_call(field_1fc, 1, 0xFFFF_FFFF, global_3);
    }
    let result_12 = call1(platform::rel(0x8076_99D0usize), this as u32);
    result_12
}

/// Runs 18 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C07F70` (`d_en_bossNP`), 524 bytes.
pub unsafe fn step_through_80c39410_80c07f70(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let frame = platform::guest_fn!(platform::rel(0x80C3_9410usize), fn(u32) -> f32)(this as u32);
    platform::guest_fn!(platform::rel(0x80C3_9380usize), fn(u32, f32) -> u32)(this as u32, frame);
    let object_604 = read_u32(this + 0x604) as usize;
    let method_6 = read_u32(object_604 + 0x1C) as usize;
    call1(method_6, (this + 0x604) as u32);
    let field_ff8 = u32::from(read_u8(this + 0xFF8));
    if field_ff8 != 0 {
        let global = read_f32(platform::rel(0x80C5_7390usize));
        write_f32(this + 0xE8, global);
    } else {
        let field_1000 = read_f32(this + 0x1000);
        write_f32(this + 0xE8, field_1000);
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method_8 = read_u32(object_60 + 0x674) as usize;
    call1(method_8, this as u32);
    let result_5 = call1(0x8016_9020, (this + 0x644) as u32);
    if result_5 != 0 {
        let field_ff8_2 = u32::from(read_u8(this + 0xFF8));
        if field_ff8_2 != 0 {
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method = read_u32(object_60_2 + 0x678) as usize;
            call1(method, this as u32);
            write_u16(this + 0x1004, 0);
            let object_60_3 = read_u32(this + 0x60) as usize;
            let method_3 = read_u32(object_60_3 + 0x658) as usize;
            let result_7 = call1(method_3, this as u32);
            if result_7 != 0 {
                let object_60_4 = read_u32(result_7.wrapping_add(0x60) as usize) as usize;
                let method_4 = read_u32(object_60_4 + 0xD4) as usize;
                call2(method_4, result_7, platform::rel(0x8082_9C70u32));
                write_u16(result_7.wrapping_add(0x8A8) as usize, 1);
            }
        }
    }
    let field_1004 = read_u16(this + 0x1004) as i16 as u32;
    let global_2 = read_f32(platform::rel(0x80C5_AD20usize));
    let method_call = platform::guest_fn!(
        platform::rel(0x80C0_77C0usize),
        fn(u32, u32, u32, f32) -> u32
    );
    method_call(this as u32, (this + 0x102) as u32, field_1004, global_2);
    let object_60_5 = read_u32(this + 0x60) as usize;
    let method_5 = read_u32(object_60_5 + 0x658) as usize;
    let result_10 = call1(method_5, this as u32);
    let chosen: u32;
    if result_10 != 0 {
        let field_8b4 = u32::from(read_u8(result_10.wrapping_add(0x8B4) as usize));
        if field_8b4 != 0 {
            call1(platform::rel(0x8067_0FA0usize), result_10);
            let result_12 = call2(
                0x8023_A0B0,
                (this + 0x600) as u32,
                platform::rel(0x80C5_AD80u32),
            );
            write_u32(stack, result_12);
            call4(
                0x8016_51F0,
                (this + 0x644) as u32,
                (this + 0x604) as u32,
                stack as u32,
                1,
            );
            let global_3 = read_f32(platform::rel(0x80C5_73B8usize));
            let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
            method_call((this + 0x604) as u32, (this + 0x644) as u32, global_3);
            let global_4 = read_f32(platform::rel(0x80C5_73BCusize));
            let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
            method_call((this + 0x644) as u32, global_4);
            write_u8(this + 0xFF8, 1);
            let object_60_6 = read_u32(this + 0x60) as usize;
            let method_9 = read_u32(object_60_6 + 0x658) as usize;
            let result_16 = call1(method_9, this as u32);
            let object_60_7 = read_u32(result_16.wrapping_add(0x60) as usize) as usize;
            let method_2 = read_u32(object_60_7 + 0xD4) as usize;
            call2(method_2, result_16, platform::rel(0x8082_9C30u32));
            let field_ffc = read_u32(this + 0xFFC);
            write_u32(this + 0xFFC, field_ffc.wrapping_add(1));
        }
        let field_ffc_2 = read_u32(this + 0xFFC);
        let global_5 = read_u16(platform::rel(0x80C5_AD04usize)) as i16 as u32;
        let chosen_2: u32;
        if field_ffc_2 >= global_5 {
            let object_60_8 = read_u32(this + 0x60) as usize;
            let method_7 = read_u32(object_60_8 + 0xD4) as usize;
            let result_18 = call2(method_7, this as u32, platform::rel(0x80C6_CFE0u32));
            chosen_2 = result_18;
        } else {
            chosen_2 = platform::rel(0x80C5_ACF0u32);
        }
        chosen = chosen_2;
    } else {
        chosen = result_10;
    }
    chosen
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C39AB0` (`d_en_bossNP`), 328 bytes.
pub unsafe fn step_through_801690e0_80c39ab0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method_2 = read_u32(object_544 + 0x28) as usize;
    call3(method_2, (this + 0x544) as u32, 0x53B, 0);
    let global = read_f32(platform::rel(0x80C5_85CCusize));
    let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
    let result_2 = method_call((this + 0x644) as u32, global);
    if result_2 != 0 {
        let object_544_2 = read_u32(this + 0x544) as usize;
        let method_5 = read_u32(object_544_2 + 0x24) as usize;
        call3(method_5, (this + 0x544) as u32, 0x53C, 0);
    } else {
        let global_2 = read_f32(platform::rel(0x80C5_8608usize));
        let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
        let result_4 = method_call((this + 0x644) as u32, global_2);
        if result_4 != 0 {
            let object_544_3 = read_u32(this + 0x544) as usize;
            let method = read_u32(object_544_3 + 0x24) as usize;
            call3(method, (this + 0x544) as u32, 0x53D, 0);
        }
    }
    let frame = platform::guest_fn!(platform::rel(0x80C3_9410usize), fn(u32) -> f32)(this as u32);
    platform::guest_fn!(platform::rel(0x80C3_9380usize), fn(u32, f32) -> u32)(this as u32, frame);
    let object_604 = read_u32(this + 0x604) as usize;
    let method_6 = read_u32(object_604 + 0x1C) as usize;
    call1(method_6, (this + 0x604) as u32);
    call1(0x8006_CD90, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_11 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_11 != 0 {
        let field_ec = read_f32(this + 0xEC);
        let global_3 = read_f32(platform::rel(0x80C5_859Cusize));
        if field_ec < global_3 {
            write_f32(this + 0xEC, global_3);
        }
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60 + 0x650) as usize;
    let result_12 = call1(method_3, this as u32);
    let chosen: u32;
    if result_12 != 0 {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60_2 + 0xD4) as usize;
        let result_13 = call2(method_4, this as u32, platform::rel(0x80C6_FA74u32));
        chosen = result_13;
    } else {
        chosen = result_12;
    }
    chosen
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C133E0` (`d_en_bossNP`), 380 bytes.
pub unsafe fn step_through_8006cde0_80c133e0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let field_1108 = read_u32(this + 0x1108);
    let global = read_f32(platform::rel(0x80C5_7780usize));
    let field_d4 = read_f32(this + 0xD4);
    let object_10f4 =
        read_u32((((this as u32).wrapping_add(field_1108 << 2)).wrapping_add(0x10F4)) as usize)
            as usize;
    let global_2 = read_f32(platform::rel(0x80C5_D344usize));
    let field_b0 = read_f32(object_10f4 + 0xB0);
    write_u32(stack + 0x18, 0x4330_0000);
    let global_3 = f64::from_bits(
        (u64::from(read_u32(platform::rel(0x80C5_7788usize))) << 32)
            | u64::from(read_u32(platform::rel(0x80C5_7788usize) + 4)),
    );
    let global_4 = read_f32(platform::rel(0x80C5_D3ACusize));
    let global_5 = read_f32(platform::rel(0x80C5_7784usize));
    write_f32(
        stack + 8,
        fadds(
            f64::from(global_2),
            f64::from(fsubs(
                f64::from(field_b0),
                f64::from((f64::from(global) * f64::from(field_d4)) as f32),
            )),
        ),
    );
    let field_10ec = read_f32(this + 0x10EC);
    write_f32(stack + 4, fadds(f64::from(field_10ec), f64::from(global_4)));
    let object_348 = u32::from(read_u8(this + 0x348));
    let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
    write_u32(stack + 0x1C, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
    let local_20 = f64::from_bits(
        (u64::from(read_u32(stack + 0x18)) << 32) | u64::from(read_u32(stack + 0x18 + 4)),
    );
    write_f32(
        stack,
        (f64::from(global_5) * f64::from(fsubs(local_20, global_3))) as f32,
    );
    let method_call = platform::guest_fn!(
        platform::rel(0x80C1_3560usize),
        fn(u32, u32, u32, u32, u32, u32, f32, f32, f32) -> f32
    );
    let ratio = method_call(
        (this + 0xB0) as u32,
        (stack + 8) as u32,
        (stack + 4) as u32,
        platform::rel(0x80C5_0000u32),
        0x8042_C1A0,
        platform::rel(0x80C5_D318u32),
        fsubs(local_20, global_3),
        global_3 as f32,
        field_10ec,
    );
    let method_call =
        platform::guest_fn!(platform::rel(0x80C0_5CB0usize), fn(u32, u32, f32) -> f32);
    let result_5 = method_call(stack as u32, platform::rel(0x80C5_D2FCu32), ratio);
    let field_b4 = read_f32(this + 0xB4);
    write_u32(stack + 0x24, fctiwz(result_5));
    let local_2c = read_u32(stack + 0x24);
    write_u16(this + 0x104, local_2c as u16);
    let field_b0_2 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack + 0xC, field_ac);
    write_f32(stack + 0x10, field_b0_2);
    write_f32(stack + 0x14, field_b4);
    let object_fbc = read_u32(this + 0xFBC) as usize;
    let method_3 = read_u32(object_fbc + 0xA0) as usize;
    let method_call =
        platform::guest_fn!(method_3, fn(u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call(
        (this + 0xFBC) as u32,
        platform::rel(0x80C5_D300u32),
        0,
        (stack + 0xC) as u32,
        0,
        0,
        field_b4,
        field_ac,
    );
    let result_7 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    let chosen: u32;
    if result_7 != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        let result_8 = call2(method_2, this as u32, platform::rel(0x80C6_DC6Cu32));
        chosen = result_8;
    } else {
        chosen = result_7;
    }
    chosen
}

/// Runs 18 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C22360` (`d_en_bossNP`), 540 bytes.
pub unsafe fn step_through_80064af0_80c22360(this: usize) -> u32 {
    // The original's frame of 0xd0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 50]);
    let stack = locals.as_mut_ptr() as usize;
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack + 0x28, field_ac);
    write_f32(stack + 0x2C, field_b0);
    write_f32(stack + 0x30, field_b4);
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    write_u16(stack + 0x14, field_100 as u16);
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    write_u16(stack + 0x16, field_102 as u16);
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    write_u16(stack + 0x18, field_104 as u16);
    let method_call = platform::guest_fn!(0x8006_4AF0, fn(u32, u32, u32, f32, f32) -> u32);
    method_call(
        (stack + 0x28) as u32,
        (stack + 0x14) as u32,
        1,
        field_b0,
        field_ac,
    );
    let local_30 = read_f32(stack + 0x28);
    let local_34 = read_f32(stack + 0x2C);
    let local_38 = read_f32(stack + 0x30);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, local_30, local_34, local_38);
    let local_1e = u32::from(read_u16(stack + 0x16));
    write_u16(stack + 8, local_1e as u16);
    call2(0x8016_EDD0, (this + 0x7C) as u32, (stack + 8) as u32);
    let local_1c = u32::from(read_u16(stack + 0x14));
    write_u16(stack + 4, local_1c as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let local_20 = u32::from(read_u16(stack + 0x18));
    write_u16(stack, local_20 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x604) as u32, (this + 0x7C) as u32);
    let field_e4 = read_f32(this + 0xE4);
    let field_e0 = read_f32(this + 0xE0);
    let field_dc = read_f32(this + 0xDC);
    write_f32(stack + 0x1C, field_dc);
    write_f32(stack + 0x20, field_e0);
    write_f32(stack + 0x24, field_e4);
    let method_call = platform::guest_fn!(0x8016_A150, fn(u32, u32, f32, f32) -> u32);
    method_call(
        (this + 0x604) as u32,
        (stack + 0x1C) as u32,
        field_e0,
        field_dc,
    );
    call2(0x8016_A1A0, (this + 0x604) as u32, 0);
    let ratio = platform::guest_fn!(platform::rel(0x80C2_2580usize), fn(u32, u32, u32) -> f32)(
        (this + 0x754) as u32,
        platform::rel(0x80C6_1170u32),
        platform::rel(0x80C6_1172u32),
    );
    let method_call =
        platform::guest_fn!(platform::rel(0x80C0_5CB0usize), fn(u32, u32, f32) -> f32);
    let result_10 = method_call(
        platform::rel(0x80C6_1174u32),
        platform::rel(0x80C6_1178u32),
        ratio,
    );
    let result_11 = call1(0x8016_8400, (this + 0x604) as u32);
    write_u32(stack + 0x10, result_11);
    let object_608 = read_u32(this + 0x608) as usize;
    let chosen: u32;
    if (object_608 as u32) != 0 {
        write_u32(stack + 0xC, 0x802F_8FF0);
        let vtable = read_u32(object_608) as usize;
        let method = read_u32(vtable + 8) as usize;
        let result_12 = call2(method, object_608 as u32, (stack + 0xC) as u32);
        let chosen_2: u32;
        if result_12 != 0 {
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
        chosen_3 = object_608 as u32;
    } else {
        chosen_3 = 0;
    }
    let result_13 = call2(
        0x8023_B760,
        (stack + 0x10) as u32,
        platform::rel(0x80C6_117Cu32),
    );
    let field_c = read_u32(result_13.wrapping_add(0xC) as usize);
    call3(0x8025_C660, (stack + 0x68) as u32, chosen_3, field_c);
    let result_15 = call2(0x8025_C470, (stack + 0x68) as u32, 0);
    let field_0 = read_u32(result_15 as usize);
    let global = read_f32(platform::rel(0x80C5_7CE8usize));
    write_u32(result_15 as usize, field_0 & 0xFFFF_FFF7);
    write_f32(result_15.wrapping_add(0x18) as usize, result_10);
    write_f32(result_15.wrapping_add(0x14) as usize, global);
    let result_16 = call2(
        0x8023_B760,
        (stack + 0x10) as u32,
        platform::rel(0x80C6_1188u32),
    );
    let field_c_2 = read_u32(result_16.wrapping_add(0xC) as usize);
    call3(0x8025_C660, (stack + 0x34) as u32, chosen_3, field_c_2);
    let result_18 = call2(0x8025_C470, (stack + 0x34) as u32, 0);
    let field_0_2 = read_u32(result_18 as usize);
    let global_2 = read_f32(platform::rel(0x80C5_7CE8usize));
    write_u32(result_18 as usize, field_0_2 & 0xFFFF_FFF7);
    write_f32(result_18.wrapping_add(0x18) as usize, result_10);
    write_f32(result_18.wrapping_add(0x14) as usize, global_2);
    result_18
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C2CD40` (`d_en_bossNP`), 244 bytes.
pub unsafe fn step_through_80c25cb0_80c2cd40(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_540 = read_u32(this + 0x540);
    let chosen: u32;
    if field_540 == 0 {
        let object_548 = read_u32(this + 0x548) as usize;
        let method_4 = read_u32(object_548 + 0x1C) as usize;
        call1(method_4, (this + 0x548) as u32);
        let object_5c0 = read_u32(this + 0x5C0) as usize;
        let method_2 = read_u32(object_5c0 + 0x14) as usize;
        call1(method_2, (this + 0x5C0) as u32);
        let global = read_u32(platform::rel(0x80C6_34D0usize));
        write_u32(stack + 4, global);
        let ratio = platform::guest_fn!(platform::rel(0x80C2_5CB0usize), fn(u32, u32, u32) -> f32)(
            (this + 0x624) as u32,
            platform::rel(0x80C6_3428u32),
            (stack + 4) as u32,
        );
        let global_2 = read_u16(platform::rel(0x80C6_34C8usize)) as i16 as u32;
        write_u16(stack + 2, global_2 as u16);
        write_u16(stack, 0);
        let result_4 = platform::guest_fn!(
            platform::rel(0x80C2_3940usize),
            fn(u32, u32, f32) -> u32
        )((stack + 2) as u32, stack as u32, ratio);
        write_u16(this + 0x102, result_4 as u16);
        let field_624 = read_u32(this + 0x624);
        let local_c = read_u32(stack + 4);
        if (field_624 as i32) < (local_c as i32) {
            return field_624;
        }
        let local_8 = read_u16(stack) as i16 as u32;
        write_u16(this + 0x102, local_8 as u16);
        write_u32(this + 0x624, 0xFFFF_FFFF);
        write_u32(this + 0x540, 1);
        chosen = 0xFFFF_FFFF;
    } else {
        let object_548_2 = read_u32(this + 0x548) as usize;
        let method = read_u32(object_548_2 + 0x1C) as usize;
        call1(method, (this + 0x548) as u32);
        let object_5c0_2 = read_u32(this + 0x5C0) as usize;
        let method_3 = read_u32(object_5c0_2 + 0x14) as usize;
        let result_6 = call1(method_3, (this + 0x5C0) as u32);
        chosen = result_6;
    }
    chosen
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C141A0` (`d_en_bossNP`), 368 bytes.
pub unsafe fn step_through_8006cde0_80c141a0(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let object_6d8 = read_u32(this + 0x6D8) as usize;
    let method_2 = read_u32(object_6d8 + 0x1C) as usize;
    call1(method_2, (this + 0x6D8) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_5 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_5 != 0 {
        let global = read_f32(platform::rel(0x80C5_7770usize));
        write_f32(this + 0xEC, global);
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method_4 = read_u32(object_60 + 0x590) as usize;
    let result_6 = call1(method_4, this as u32);
    let field_360 = read_u32(this + 0x360);
    let chosen: u32;
    if field_360 != 1 {
        if field_360 == 2 {
            let field_500 = u32::from(read_u16(this + 0x500));
            let chosen_2: u32;
            if field_500 == 0 {
                let result_7 = call1(0x8016_9020, (this + 0x644) as u32);
                let chosen_3: u32;
                if result_7 != 0 {
                    let object_60_2 = read_u32(this + 0x60) as usize;
                    let method_5 = read_u32(object_60_2 + 0x494) as usize;
                    let result_8 = call1(method_5, this as u32);
                    chosen_3 = result_8;
                } else {
                    chosen_3 = result_7;
                }
                chosen_2 = chosen_3;
            } else {
                chosen_2 = result_6;
            }
            return chosen_2;
        }
        chosen = result_6;
    } else {
        let field_794 = read_u32(this + 0x794);
        let chosen_4: u32;
        if field_794 & 1 == 0 {
            let object_60_3 = read_u32(this + 0x60) as usize;
            let method_6 = read_u32(object_60_3 + 0x504) as usize;
            let frame = platform::guest_fn!(method_6, fn(u32) -> f32)(this as u32);
            let result_10 =
                platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32)((this + 0x644) as u32, frame);
            if result_10 != 0 {
                let field_794_2 = read_u32(this + 0x794);
                write_u32(this + 0x794, field_794_2 | 1);
            }
            chosen_4 = result_10;
        } else {
            chosen_4 = result_6;
        }
        let field_794_3 = read_u32(this + 0x794);
        let chosen_5: u32;
        if field_794_3 & 2 != 0 {
            let object_60_4 = read_u32(this + 0x60) as usize;
            let method_3 = read_u32(object_60_4 + 0x508) as usize;
            let frame = platform::guest_fn!(method_3, fn(u32) -> f32)(this as u32);
            let result_12 =
                platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32)((this + 0x644) as u32, frame);
            if result_12 != 0 {
                let field_794_4 = read_u32(this + 0x794);
                write_u32(this + 0x794, field_794_4 & 0xFFFF_FFFD);
            }
            chosen_5 = result_12;
        } else {
            chosen_5 = chosen_4;
        }
        let field_794_5 = read_u32(this + 0x794);
        if field_794_5 == 1 {
            let result_13 = call1(0x800A_A4F0, this as u32);
            write_u32(this + 0x360, 2);
            return result_13;
        }
        chosen = chosen_5;
    }
    chosen
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C400D0` (`d_en_bossNP`), 324 bytes.
pub unsafe fn step_through_8006cde0_80c400d0(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method_3 = read_u32(object_604 + 0x1C) as usize;
    call1(method_3, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    let chosen: u32;
    if result_4 != 0 {
        let global = read_f32(platform::rel(0x80C5_8824usize));
        write_f32(this + 0xEC, global);
        chosen = platform::rel(0x80C6_0000u32);
    } else {
        chosen = result_4;
    }
    let field_360 = read_u32(this + 0x360);
    let chosen_2: u32;
    if field_360 != 1 {
        if field_360 == 2 {
            let result_5 = call1(0x8016_9020, (this + 0x644) as u32);
            let chosen_3: u32;
            if result_5 != 0 {
                let object_60 = read_u32(this + 0x60) as usize;
                let method_2 = read_u32(object_60 + 0xD4) as usize;
                let result_6 = call2(method_2, this as u32, 0x8035_8384);
                chosen_3 = result_6;
            } else {
                chosen_3 = result_5;
            }
            return chosen_3;
        }
        chosen_2 = chosen;
    } else {
        let field_770 = read_u32(this + 0x770);
        let chosen_4: u32;
        if field_770 == 0 {
            chosen_4 = 0;
        } else {
            let result_7 = call1(0x8016_2D00, field_770);
            chosen_4 = result_7;
        }
        call2(0x800A_A6A0, this as u32, chosen_4);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60_2 + 0x514) as usize;
        let frame = platform::guest_fn!(method_4, fn(u32) -> f32)(this as u32);
        let result_10 =
            platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32)((this + 0x644) as u32, frame);
        if result_10 != 0 {
            let object_60_3 = read_u32(this + 0x60) as usize;
            let method_5 = read_u32(object_60_3 + 0x4E8) as usize;
            call1(method_5, this as u32);
            let object_60_4 = read_u32(this + 0x60) as usize;
            let method = read_u32(object_60_4 + 0x58C) as usize;
            call1(method, this as u32);
            let global_2 = read_f32(platform::rel(0x80C5_8824usize));
            let method_call = platform::guest_fn!(0x8016_62F0, fn(u32, u32, f32) -> u32);
            method_call((this + 0x67C) as u32, 1, global_2);
            write_u32(this + 0x770, 0);
            write_u32(this + 0x360, 2);
            return 0;
        }
        chosen_2 = result_10;
    }
    chosen_2
}

/// Calls `0x800A9FC0`.
///
/// # Original (untabled)
/// - Address: `0x80C4B950` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800a9fc0_80c4b950(arg3: u32) -> f32 {
    platform::guest_fn!(0x800A_9FC0, fn(u32) -> f32)(arg3)
}
