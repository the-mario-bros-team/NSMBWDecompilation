//! `d_basesNP` functions reached only through tables, translated from the listings by
//! script (straight-line code and forward branches). Regenerate instead of editing.

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{call1, call2, call3, call4, call5, call6, fadds, fsubs, read_f32, read_u16, read_u32, read_u8, write_f32, write_u16, write_u32, write_u8};
use crate::runtime::cpp::{ptmf_scall_target, Descriptor};
use super::fctiwz;

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8066C1E0` (`d_basesNP`), 224 bytes.
pub unsafe fn step_through_802be540_8066c1e0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_8F10usize));
    let global_2 = read_f32(platform::rel(0x807C_8EACusize));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x584, field_ac);
    write_f32(this + 0x588, field_b0);
    write_f32(this + 0x58C, field_b4);
    write_f32(this + 0xDC, global_2);
    write_f32(this + 0xE0, global_2);
    write_f32(this + 0xE4, global_2);
    write_f32(this + 0x598, global);
    write_f32(this + 0x594, global);
    write_f32(this + 0x590, global);
    write_f32(this + 0x59C, global);
    write_u8(this + 0x5A0, 0);
    write_u32(this + 0x5A4, 0);
    write_u16(this + 0x5A8, 0);
    write_u32(this + 0x5AC, 0);
    write_f32(this + 0x5B8, global);
    write_f32(this + 0x5B4, global);
    write_f32(this + 0x5B0, global);
    let method_call = platform::guest_fn!(0x802B_E540, fn(u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x5BC) as u32, platform::rel(0x807C_8EA8u32), field_b4, field_b0, field_ac, global_2);
    let global_3 = read_f32(platform::rel(0x807C_8F10usize));
    write_f32(this + 0x5EC, global_3);
    write_u16(this + 0x5F0, 0);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x807C_8EECu32));
    let field_120 = read_u32(this + 0x120);
    write_u32(this + 0x380, 2);
    write_u32(this + 0x120, field_120 & 0xFFFF_FFF7);
    write_u8(this + 0x5F2, 0);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8066C710` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8066c710() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8066C7C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8066c7c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8066C7D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8066c7d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8066C7E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8066c7e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8066C860` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8066c860() {
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x8066C950` (`d_basesNP`), 52 bytes.
pub unsafe fn call_slot_10_8066c950(this: usize) -> u32 {
    let field_120 = read_u32(this + 0x120);
    let field_b0 = read_f32(this + 0xB0);
    write_u32(this + 0x120, field_120 | 8);
    write_u8(this + 0x124, 1);
    write_f32(this + 0x5EC, field_b0);
    write_u16(this + 0x5F0, 0);
    let object_5f4 = read_u32(this + 0x5F4) as usize;
    let method = read_u32(object_5f4 + 0x10) as usize;
    let result = call3(method, (this + 0x5F4) as u32, 1, field_120 | 8);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8066C990` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8066c990() {
}

/// Stores 7 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x8066CA90` (`d_basesNP`), 64 bytes.
pub unsafe fn copy_into_e8_8066ca90(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x807C_8F10usize));
    let global_2 = read_f32(platform::rel(0x807C_8EBCusize));
    let field_590 = read_f32(this + 0x590);
    let field_594 = read_f32(this + 0x594);
    let field_598 = read_f32(this + 0x598);
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global_2);
    write_f32(this + 0xF0, global);
    write_f32(this + 0x114, global);
    write_f32(this + 0xAC, field_590);
    write_f32(this + 0xB0, field_594);
    write_f32(this + 0xB4, field_598);
    field_594
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8066CAD0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8066cad0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8066CC80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8066cc80() {
}

/// Stores 7 fields, starting at `+0xDC`.
///
/// # Original (untabled)
/// - Address: `0x8066CD20` (`d_basesNP`), 60 bytes.
pub unsafe fn copy_into_dc_8066cd20(this: usize) {
    let field_120 = read_u32(this + 0x120);
    let global = read_f32(platform::rel(0x807C_8F38usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_u16(this + 0x102, 0x4000);
    write_u16(this + 0x5A8, 0x2A);
    write_u32(this + 0x360, 1);
    write_u32(this + 0x120, field_120 & 0xFFFF_FFF7);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8066CD60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8066cd60() {
}

/// Stores 2 fields, starting at `+0x124`.
///
/// # Original (untabled)
/// - Address: `0x8066CE60` (`d_basesNP`), 24 bytes.
pub unsafe fn copy_into_124_8066ce60(this: usize) {
    let field_120 = read_u32(this + 0x120);
    write_u8(this + 0x124, 0);
    write_u32(this + 0x120, field_120 & 0xFFFF_FFF7);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8066CE80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8066ce80() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8066CE90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8066ce90() {
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8066CEA0` (`d_basesNP`), 1388 bytes.
pub unsafe fn step_through_8015f7c0_8066cea0() -> u32 {
    // The original's frame of 0x120 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 70]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_955Cusize));
    let global_2 = read_u32(platform::rel(0x807E_9560usize));
    let global_3 = read_u32(platform::rel(0x807E_9564usize));
    let global_4 = read_u32(platform::rel(0x807E_9568usize));
    let global_5 = read_u32(platform::rel(0x807E_956Cusize));
    let global_6 = read_u32(platform::rel(0x807E_9570usize));
    let global_7 = read_u32(platform::rel(0x807E_9574usize));
    let global_8 = read_u32(platform::rel(0x807E_9578usize));
    let global_9 = read_u32(platform::rel(0x807E_957Cusize));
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
    method_call(platform::rel(0x8082_9708u32), platform::rel(0x807E_9658u32), platform::rel(0x807E_9574u32), global_8, global_7, global_6, global_5, global_4);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x8082_9708usize), platform::rel(0x807E_9764u32));
    write_u32(platform::rel(0x8082_9714usize), local_f8);
    write_u32(platform::rel(0x8082_9718usize), local_fc);
    write_u32(platform::rel(0x8082_971Cusize), local_100);
    write_u32(platform::rel(0x8082_9720usize), local_ec);
    write_u32(platform::rel(0x8082_9724usize), local_f0);
    write_u32(platform::rel(0x8082_9728usize), local_f4);
    write_u32(platform::rel(0x8082_972Cusize), local_e0);
    write_u32(platform::rel(0x8082_9730usize), local_e4);
    write_u32(platform::rel(0x8082_9734usize), local_e8);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_9708u32), platform::rel(0x8066_D410u32), platform::rel(0x8082_96F8u32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_10 = read_u32(platform::rel(0x807E_9580usize));
    let global_11 = read_u32(platform::rel(0x807E_9584usize));
    let global_12 = read_u32(platform::rel(0x807E_9588usize));
    let global_13 = read_u32(platform::rel(0x807E_958Cusize));
    let global_14 = read_u32(platform::rel(0x807E_9590usize));
    let global_15 = read_u32(platform::rel(0x807E_9594usize));
    let global_16 = read_u32(platform::rel(0x807E_9598usize));
    let global_17 = read_u32(platform::rel(0x807E_959Cusize));
    let global_18 = read_u32(platform::rel(0x807E_95A0usize));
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
    method_call(platform::rel(0x8082_9748u32), platform::rel(0x807E_967Cu32), platform::rel(0x807E_9598u32), global_17, global_16, global_15, global_14, global_13);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x8082_9748usize), platform::rel(0x807E_9764u32));
    write_u32(platform::rel(0x8082_9754usize), local_d4);
    write_u32(platform::rel(0x8082_9758usize), local_d8);
    write_u32(platform::rel(0x8082_975Cusize), local_dc);
    write_u32(platform::rel(0x8082_9760usize), local_c8);
    write_u32(platform::rel(0x8082_9764usize), local_cc);
    write_u32(platform::rel(0x8082_9768usize), local_d0);
    write_u32(platform::rel(0x8082_976Cusize), local_bc);
    write_u32(platform::rel(0x8082_9770usize), local_c0);
    write_u32(platform::rel(0x8082_9774usize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_9748u32), platform::rel(0x8066_D410u32), platform::rel(0x8082_9738u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_19 = read_u32(platform::rel(0x807E_95A4usize));
    let global_20 = read_u32(platform::rel(0x807E_95A8usize));
    let global_21 = read_u32(platform::rel(0x807E_95ACusize));
    let global_22 = read_u32(platform::rel(0x807E_95B0usize));
    let global_23 = read_u32(platform::rel(0x807E_95B4usize));
    let global_24 = read_u32(platform::rel(0x807E_95B8usize));
    let global_25 = read_u32(platform::rel(0x807E_95BCusize));
    let global_26 = read_u32(platform::rel(0x807E_95C0usize));
    let global_27 = read_u32(platform::rel(0x807E_95C4usize));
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
    method_call(platform::rel(0x8082_9788u32), platform::rel(0x807E_96A0u32), platform::rel(0x807E_95BCu32), global_26, global_25, global_24, global_23, global_22);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x8082_9788usize), platform::rel(0x807E_9764u32));
    write_u32(platform::rel(0x8082_9794usize), local_b0);
    write_u32(platform::rel(0x8082_9798usize), local_b4);
    write_u32(platform::rel(0x8082_979Cusize), local_b8);
    write_u32(platform::rel(0x8082_97A0usize), local_a4);
    write_u32(platform::rel(0x8082_97A4usize), local_a8);
    write_u32(platform::rel(0x8082_97A8usize), local_ac);
    write_u32(platform::rel(0x8082_97ACusize), local_98);
    write_u32(platform::rel(0x8082_97B0usize), local_9c);
    write_u32(platform::rel(0x8082_97B4usize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_9788u32), platform::rel(0x8066_D410u32), platform::rel(0x8082_9778u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_28 = read_u32(platform::rel(0x807E_95C8usize));
    let global_29 = read_u32(platform::rel(0x807E_95CCusize));
    let global_30 = read_u32(platform::rel(0x807E_95D0usize));
    let global_31 = read_u32(platform::rel(0x807E_95D4usize));
    let global_32 = read_u32(platform::rel(0x807E_95D8usize));
    let global_33 = read_u32(platform::rel(0x807E_95DCusize));
    let global_34 = read_u32(platform::rel(0x807E_95E0usize));
    let global_35 = read_u32(platform::rel(0x807E_95E4usize));
    let global_36 = read_u32(platform::rel(0x807E_95E8usize));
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
    method_call(platform::rel(0x8082_97C8u32), platform::rel(0x807E_96C4u32), platform::rel(0x807E_95E0u32), global_35, global_34, global_33, global_32, global_31);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_97C8usize), platform::rel(0x807E_9764u32));
    write_u32(platform::rel(0x8082_97D4usize), local_8c);
    write_u32(platform::rel(0x8082_97D8usize), local_90);
    write_u32(platform::rel(0x8082_97DCusize), local_94);
    write_u32(platform::rel(0x8082_97E0usize), local_80);
    write_u32(platform::rel(0x8082_97E4usize), local_84);
    write_u32(platform::rel(0x8082_97E8usize), local_88);
    write_u32(platform::rel(0x8082_97ECusize), local_74);
    write_u32(platform::rel(0x8082_97F0usize), local_78);
    write_u32(platform::rel(0x8082_97F4usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_97C8u32), platform::rel(0x8066_D410u32), platform::rel(0x8082_97B8u32), local_78, local_74, local_88, local_84, local_80);
    let global_37 = read_u32(platform::rel(0x807E_95ECusize));
    let global_38 = read_u32(platform::rel(0x807E_95F0usize));
    let global_39 = read_u32(platform::rel(0x807E_95F4usize));
    let global_40 = read_u32(platform::rel(0x807E_95F8usize));
    let global_41 = read_u32(platform::rel(0x807E_95FCusize));
    let global_42 = read_u32(platform::rel(0x807E_9600usize));
    let global_43 = read_u32(platform::rel(0x807E_9604usize));
    let global_44 = read_u32(platform::rel(0x807E_9608usize));
    let global_45 = read_u32(platform::rel(0x807E_960Cusize));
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
    method_call(platform::rel(0x8082_9808u32), platform::rel(0x807E_96E8u32), platform::rel(0x807E_9604u32), global_44, global_43, global_42, global_41, global_40);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_9808usize), platform::rel(0x807E_9764u32));
    write_u32(platform::rel(0x8082_9814usize), local_68);
    write_u32(platform::rel(0x8082_9818usize), local_6c);
    write_u32(platform::rel(0x8082_981Cusize), local_70);
    write_u32(platform::rel(0x8082_9820usize), local_5c);
    write_u32(platform::rel(0x8082_9824usize), local_60);
    write_u32(platform::rel(0x8082_9828usize), local_64);
    write_u32(platform::rel(0x8082_982Cusize), local_50);
    write_u32(platform::rel(0x8082_9830usize), local_54);
    write_u32(platform::rel(0x8082_9834usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_9808u32), platform::rel(0x8066_D410u32), platform::rel(0x8082_97F8u32), local_54, local_50, local_64, local_60, local_5c);
    let global_46 = read_u32(platform::rel(0x807E_9610usize));
    let global_47 = read_u32(platform::rel(0x807E_9614usize));
    let global_48 = read_u32(platform::rel(0x807E_9618usize));
    let global_49 = read_u32(platform::rel(0x807E_961Cusize));
    let global_50 = read_u32(platform::rel(0x807E_9620usize));
    let global_51 = read_u32(platform::rel(0x807E_9624usize));
    let global_52 = read_u32(platform::rel(0x807E_9628usize));
    let global_53 = read_u32(platform::rel(0x807E_962Cusize));
    let global_54 = read_u32(platform::rel(0x807E_9630usize));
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
    method_call(platform::rel(0x8082_9848u32), platform::rel(0x807E_9710u32), platform::rel(0x807E_9628u32), global_53, global_52, global_51, global_50, global_49);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_9848usize), platform::rel(0x807E_9764u32));
    write_u32(platform::rel(0x8082_9854usize), local_44);
    write_u32(platform::rel(0x8082_9858usize), local_48);
    write_u32(platform::rel(0x8082_985Cusize), local_4c);
    write_u32(platform::rel(0x8082_9860usize), local_38);
    write_u32(platform::rel(0x8082_9864usize), local_3c);
    write_u32(platform::rel(0x8082_9868usize), local_40);
    write_u32(platform::rel(0x8082_986Cusize), local_2c);
    write_u32(platform::rel(0x8082_9870usize), local_30);
    write_u32(platform::rel(0x8082_9874usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_9848u32), platform::rel(0x8066_D410u32), platform::rel(0x8082_9838u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_55 = read_u32(platform::rel(0x807E_9634usize));
    let global_56 = read_u32(platform::rel(0x807E_9638usize));
    let global_57 = read_u32(platform::rel(0x807E_963Cusize));
    let global_58 = read_u32(platform::rel(0x807E_9640usize));
    let global_59 = read_u32(platform::rel(0x807E_9644usize));
    let global_60 = read_u32(platform::rel(0x807E_9648usize));
    let global_61 = read_u32(platform::rel(0x807E_964Cusize));
    let global_62 = read_u32(platform::rel(0x807E_9650usize));
    let global_63 = read_u32(platform::rel(0x807E_9654usize));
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
    method_call(platform::rel(0x8082_9888u32), platform::rel(0x807E_9738u32), platform::rel(0x807E_964Cu32), global_62, global_61, global_60, global_59, global_58);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_9888usize), platform::rel(0x807E_9764u32));
    write_u32(platform::rel(0x8082_9894usize), local_20);
    write_u32(platform::rel(0x8082_9898usize), local_24);
    write_u32(platform::rel(0x8082_989Cusize), local_28);
    write_u32(platform::rel(0x8082_98A0usize), local_14);
    write_u32(platform::rel(0x8082_98A4usize), local_18);
    write_u32(platform::rel(0x8082_98A8usize), local_1c);
    write_u32(platform::rel(0x8082_98ACusize), global_55);
    write_u32(platform::rel(0x8082_98B0usize), local_c);
    write_u32(platform::rel(0x8082_98B4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_14 = method_call(platform::rel(0x8082_9888u32), platform::rel(0x8066_D410u32), platform::rel(0x8082_9878u32), local_c, global_55, local_1c, local_18, local_14);
    result_14
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8066D470` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8066d470(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8066D500` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8066d500(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8066DAA0` (`d_basesNP`), 68 bytes.
/// - Observed: `f1` is never set; `0x8066B470` only stores it (`+0x588`, `+0xB0`),
///   so the same value also reaches the virtual call.
pub unsafe fn step_through_8066b470_8066daa0(this: usize, value: f32) -> u32 {
    let field_44c = read_u32(this + 0x44C);
    let target = platform::rel(0x8066_B470usize);
    #[cfg(feature = "guest-memory")]
    let value = platform::call_registers(target, &[field_44c], &[value as f64])
        .expect("member update failed")
        .f1;
    #[cfg(not(feature = "guest-memory"))]
    {
        let store = platform::guest_fn!(target, fn(u32, f32));
        store(field_44c, value);
    }
    let object_44c = read_u32(this + 0x44C) as usize;
    let object_60 = read_u32(object_44c + 0x60) as usize;
    let method = read_u32(object_60 + 0x2AC) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, f64) -> u32);
    let result_2 = method_call(object_44c as u32, value as f64);
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8066DB60` (`d_basesNP`), 72 bytes.
pub unsafe fn step_through_8066daf0_8066db60(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x8066_DAF0usize), arg3);
    let chosen: u32;
    if result != 0 {
        call4(0x8010_2260, 3, 0, 0, 4);
        chosen = 0;
    } else {
        chosen = 1;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8066DBB0` (`d_basesNP`), 68 bytes.
pub unsafe fn step_through_8066dcf0_8066dbb0(this: usize) -> u32 {
    let field_404 = u32::from(read_u8(this + 0x404));
    if field_404 == 0 {
        call1(platform::rel(0x8066_DCF0usize), this as u32);
    }
    call1(0x8001_CCB0, this as u32);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8066DC00` (`d_basesNP`), 52 bytes.
pub unsafe fn step_through_8001cd10_8066dc00(arg3: u32) -> u32 {
    call1(0x8001_CD10, arg3);
    let global = read_u32(0x8042_9C94);
    call2(0x8005_CA50, global, 1);
    1
}

/// Calls `0x80162D50`.
///
/// # Original (untabled)
/// - Address: `0x8066DC40` (`d_basesNP`), 28 bytes.
pub unsafe fn call_80162d50_8066dc40(this: usize) -> u32 {
    let field_3e0 = read_u32(this + 0x3E0);
    let field_7f83704c = u32::from(read_u16(((field_3e0 << 1).wrapping_add(platform::rel(0x807C_8FB4u32))) as usize));
    let result = call2(0x8016_2D50, field_7f83704c, 0);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8066DC60` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_8066e3a0_8066dc60(this: usize) -> u32 {
    call1(platform::rel(0x8066_E3A0usize), this as u32);
    let pointer = read_u32(0x8042_9E00) as usize;
    let field_440 = read_f32(this + 0x440);
    let field_38 = read_f32(pointer + 0x38);
    write_f32(this + 0x43C, field_38);
    let global = read_f32(platform::rel(0x807C_8F5Cusize));
    let method_call = platform::guest_fn!(0x8015_F470, fn(u32, u32, u32, f32, f32) -> u32);
    let result_2 = method_call((this + 0x43C) as u32, platform::rel(0x807C_8F50u32), pointer as u32, field_440, global);
    let pointer_2 = read_u32(0x8042_9E00) as usize;
    let field_43c = read_f32(this + 0x43C);
    write_f32(pointer_2 + 0x58, field_43c);
    let field_3e0 = read_u32(this + 0x3E0);
    let chosen: u32;
    if field_3e0 == 4 {
        let result_3 = call2(platform::rel(0x8066_E0C0usize), this as u32, pointer_2 as u32);
        chosen = result_2 & result_3;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Calls `0x8019BC50`.
///
/// # Original (untabled)
/// - Address: `0x8066DDA0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_8019bc50_8066dda0() -> u32 {
    let global = read_u32(0x8042_A4A8);
    let result = call2(0x8019_BC50, global, 1);
    result
}

/// Calls `0x8019BD20`.
///
/// # Original (untabled)
/// - Address: `0x8066DDB0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_8019bd20_8066ddb0() -> u32 {
    let global = read_u32(0x8042_A4A8);
    let result = call2(0x8019_BD20, global, 1);
    result
}

/// Writes fixed values, starting at `+0x360`.
///
/// # Original (untabled)
/// - Address: `0x8066E480` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_360_8066e480(this: usize) {
    write_u32(this + 0x360, 1);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8066E490` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8066e490() {
}

/// Calls `0x8001D090`.
///
/// # Original (untabled)
/// - Address: `0x8066E830` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_8001d090_8066e830(arg3: u32) -> u32 {
    let result = call1(0x8001_D090, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8066E840` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8066e840() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8066E850` (`d_basesNP`), 40 bytes.
pub unsafe fn call_slot_18_8066e850(this: usize) -> u32 {
    let field_3d4 = read_u32(this + 0x3D4);
    if field_3d4 == 0 {
        return this as u32;
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call2(method, (this + 0x394) as u32, platform::rel(0x8082_9984u32));
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8066E880` (`d_basesNP`), 96 bytes.
pub unsafe fn step_through_8001cd20_8066e880(this: usize) -> u32 {
    call1(0x8001_CD20, this as u32);
    let pointer = read_u32(0x8042_A070) as usize;
    write_u8(pointer + 0xC, 1);
    write_u32(this + 0x3D0, 0x3C);
    let global = read_u32(0x8042_9D40);
    let result_2 = call3(0x8006_6A40, global, 0, pointer as u32);
    write_u32(this + 0x360, 1);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8066E8E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8066e8e0() {
}

/// Calls the virtual method in slot `+0x807E98B8`.
///
/// # Original (untabled)
/// - Address: `0x8066E8F0` (`d_basesNP`), 1644 bytes.
pub unsafe fn call_slot_807e98b8_8066e8f0(this: usize) {
    // A countdown at `+0x3D0`, then a `switch` on the step word at `+0x360`
    // (jump table `0x807E98B8`).
    let actor = this as u32;
    let timer = read_u32(this + 0x3D0);
    if timer as i32 > 0 {
        write_u32(this + 0x3D0, timer - 1);
    }
    let step = read_u32(this + 0x360);
    let timer_done = || read_u32(this + 0x3D0) == 0;
    let advance = || write_u32(this + 0x360, read_u32(this + 0x360).wrapping_add(1));
    let partner = || read_u32(this + 0x450);
    // Virtual `+0xD4` of an actor: change to the given state.
    let change_state = |object: u32, state: usize| {
        let method = read_u32(read_u32(object as usize + 0x60) as usize + 0xD4);
        call2(method as usize, object, platform::rel(state as u32) as u32);
    };
    // The player actor of each of the four slots, with whether the slot takes part.
    let player = |slot: u32| call1(0x8005_F900, slot);
    let takes_part = |slot: u32| call2(platform::rel(0x8066_E2A0u32) as usize, actor, slot) != 0;
    let height = || platform::guest_fn!(platform::rel(0x8066_E350u32), fn(u32) -> f32)(actor);
    // The model interface at `+0x394` of an actor hands out its animation object.
    let animation_is = |object: u32, state: usize| {
        let model = object + 0x394;
        let get = read_u32(read_u32(model as usize) as usize + 0x28);
        let animation = call1(get as usize, model);
        let test = read_u32(read_u32(animation as usize) as usize + 0x14);
        call2(test as usize, animation, platform::rel(state as u32) as u32) != 0
    };
    let demo_object_state = || {
        let holder = read_u32(read_u32(this + 0x458) as usize + 0xDE8);
        read_u32(holder as usize + 4)
    };
    match step {
        1 => {
            if timer_done() && read_u32(this + 0x45C) != 0 {
                change_state(partner(), 0x8082_9748);
                advance();
            }
        }
        2 => {
            let offset = height() + read_f32(platform::rel(0x807C_8F80u32) as usize);
            let scale = read_f32(platform::rel(0x807C_8F8Cu32) as usize);
            let object = partner() as usize;
            if read_f32(object + 0xB0) < read_f32(this + 0xB0) + scale * offset {
                write_u32(object + 0x120, read_u32(object + 0x120) | 8);
            }
            let second = height();
            let limit = read_f32(this + 0xB0)
                + read_f32(platform::rel(0x807C_8F8Cu32) as usize) * second;
            let object = partner();
            if read_f32(object as usize + 0xB0) < limit && animation_is(object, 0x8082_9748) {
                change_state(partner(), 0x8082_9788);
            }
            if read_u32(this + 0x454) != 0 {
                let leader = read_u32(this + 0x458);
                let method = read_u32(read_u32(leader as usize + 0x60) as usize + 0x428);
                platform::guest_fn!(method, fn(u32, f32))(leader, 3300.0);
                call1(0x8005_CB70, read_u32(0x8042_9C94));
                write_u32(read_u32(0x8042_9D40) as usize + 0x14, 1);
                advance();
            }
        }
        3 => {
            let result = call1(0x8005_CC00, read_u32(0x8042_9C94));
            if result != 0 {
                call1(0x8010_2220, result);
                write_u32(read_u32(0x8042_9E18) as usize, 1);
                write_u32(this + 0x3D0, 20);
                write_u32(read_u32(0x8042_9F10) as usize + 0x15C, 1);
                advance();
            }
        }
        4 => {
            if timer_done() {
                call2(0x8019_C250, read_u32(0x8042_A4A8), 1);
                for slot in 0..4 {
                    let actor_in_slot = player(slot);
                    if takes_part(slot) {
                        let kind = if actor_in_slot == read_u32(this + 0x458) { 4 } else { 2 };
                        call2(0x8005_2290, actor_in_slot, kind);
                    }
                }
                write_u32(this + 0x3D0, 260);
                advance();
            }
        }
        5 => {
            if read_u32(demo_object_state() as usize + 0x154) == 148 {
                change_state(partner(), 0x8082_9848);
                advance();
            }
        }
        6 => {
            let demo = demo_object_state();
            if read_u32(demo as usize + 0x154) == 148 && call1(0x8016_9020, demo + 40) != 0 {
                call1(platform::rel(0x8066_C750u32) as usize, partner());
            }
            if timer_done() {
                write_u8(read_u32(0x8042_9D48) as usize + 0xBCA, 1);
                write_u8(read_u32(0x8042_A328) as usize + 0x44C, 1);
                call1(0x8001_CDB0, actor);
                advance();
            }
        }
        7 => {
            if read_u32(read_u32(0x8042_A328) as usize + 0x444) == 0 {
                write_u32(this + 0x3D0, 40);
                write_u32(this + 0x360, step + 1);
            }
        }
        8 => {
            if !timer_done() {
                return;
            }
            let ready = call1(platform::rel(0x8066_DAF0u32) as usize, actor);
            let started = call2(0x8001_CE60, actor, u32::from(ready == 0));
            write_u32(this + 0x3D0, if started != 0 { 60 } else { 0 });
            if call1(platform::rel(0x8066_DAF0u32) as usize, actor) != 0 {
                write_u32(this + 0x3D0, 30);
                write_u32(this + 0x360, 20);
                return;
            }
            for slot in 0..4 {
                let actor_in_slot = player(slot);
                if takes_part(slot) {
                    change_state(partner(), 0x8082_9888);
                    call2(0x8005_1F30, actor_in_slot, 0);
                    call2(0x8005_2170, actor_in_slot, 147);
                    write_u32(this + 0x3D0, 40);
                    let position = platform::GuestLocal::at_frame(0x08, [0.0f32; 3]);
                    let sound = read_u32(0x8042_9D60);
                    let source = read_u32(this + 0x44C) + 0xAC;
                    call2(0x8006_A4B0, position.as_ptr() as u32, source);
                    call4(0x8019_8C30, sound, 763, position.as_ptr() as u32, 0);
                }
            }
            advance();
        }
        9 => {
            if timer_done() {
                change_state(read_u32(this + 0x44C), 0x8082_96C4);
                write_u32(this + 0x3D0, 60);
                advance();
            }
        }
        10 => {
            if timer_done() && animation_is(read_u32(this + 0x44C), 0x8082_9644) {
                for slot in 0..4 {
                    let actor_in_slot = player(slot);
                    if takes_part(slot) {
                        call3(
                            0x8005_2080,
                            actor_in_slot,
                            actor + 0x400,
                            platform::rel(0x807C_8F78u32) as u32,
                        );
                    }
                }
                advance();
            }
        }
        11 => {
            let mut all_done = true;
            for slot in 0..4 {
                let actor_in_slot = player(slot);
                if takes_part(slot) && call1(0x8005_2030, actor_in_slot) == 0 {
                    all_done = false;
                }
            }
            if all_done {
                advance();
            }
        }
        12 => {
            write_u32(read_u32(0x8042_9E18) as usize, 0);
            for slot in 0..4 {
                let actor_in_slot = player(slot);
                if actor_in_slot != 0 {
                    call2(0x8005_6C70, actor_in_slot, 85);
                }
            }
            write_u8(0x8042_A227, 1);
            call3(0x800D_0010, read_u32(0x8042_9FC0), 3, 0);
            write_u32(0x8042_9010, 0);
        }
        20 => {
            if timer_done() {
                write_u32(this + 0x360, step + 1);
            }
        }
        21 => {
            call4(0x8010_2260, 3, 0, 0, 4);
        }
        _ => {}
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8066EF60` (`d_basesNP`), 160 bytes.
pub unsafe fn step_through_8016d4b0_8066ef60(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x460) as u32) != 0 {
            if ((this + 0x460) as u32) != 0 {
                write_u32(this + 0x460, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x460) as u32, 0x8032_9958);
                if ((this + 0x460) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x460) as u32, 0);
                }
            }
        }
        if (this as u32) != 0 {
            call2(0x8006_71B0, this as u32, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8066F310` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8066f310() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x807E_97A8u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x8066F330` (`d_basesNP`), 88 bytes.
pub unsafe fn destroy_8066f330(arg3: u32, arg4: u32) {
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
/// - Address: `0x8066F420` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_8066f500_8066f420(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x8066_F500usize), field_30);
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
/// - Address: `0x8066F670` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8066f670(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8066F770` (`d_basesNP`), 140 bytes.
pub unsafe fn step_through_80162510_8066f770(this: usize) -> u32 {
    let pointer = read_u32(0x8042_9D40) as usize;
    let field_18 = read_u32(pointer + 0x18);
    let chosen: u32;
    if field_18 != 0 {
        call2(0x8016_2510, this as u32, pointer as u32);
        chosen = 0;
    } else {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0x138) as usize;
        call2(method, this as u32, pointer as u32);
        let object_394 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394 + 0x18) as usize;
        call2(method_2, (this + 0x394) as u32, platform::rel(0x8082_99C4u32));
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_3 = read_u32(object_394_2 + 0x1C) as usize;
        call1(method_3, (this + 0x394) as u32);
        chosen = 1;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8066F800` (`d_basesNP`), 464 bytes.
pub unsafe fn step_through_80064680_8066f800(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_9040usize));
    let global_2 = read_f32(platform::rel(0x807C_9044usize));
    let global_3 = read_f32(platform::rel(0x807C_904Cusize));
    let global_4 = read_f32(platform::rel(0x807C_9054usize));
    let global_5 = read_f32(platform::rel(0x807C_9048usize));
    let field_ac = read_f32(this + 0xAC);
    let field_ac_2 = read_f32(this + 0xAC);
    let global_6 = read_f32(platform::rel(0x807C_9058usize));
    let field_b0 = read_f32(this + 0xB0);
    let field_b0_2 = read_f32(this + 0xB0);
    let global_7 = read_f32(platform::rel(0x807C_9050usize));
    let field_4 = read_u32(this + 4);
    let global_8 = read_f32(platform::rel(0x807C_9060usize));
    let field_b4 = read_f32(this + 0xB4);
    let global_9 = read_f32(platform::rel(0x807C_905Cusize));
    write_f32(this + 0x3E4, field_ac_2);
    write_f32(this + 0x3E8, field_b0);
    write_f32(this + 0x3EC, field_b4);
    write_f32(this + 0x3F0, fadds(f64::from(global), f64::from(field_ac)));
    write_f32(this + 0x3F4, fadds(f64::from(global_2), f64::from(field_b0_2)));
    write_f32(this + 0x3F8, global_5);
    write_f32(this + 0x3FC, fadds(f64::from(global_3), f64::from(field_ac_2)));
    write_f32(this + 0x400, global_5);
    write_f32(this + 0x410, global_5);
    write_u32(this + 0x420, 0);
    write_f32(this + 0x404, global_5);
    write_f32(this + 0x414, global_5);
    write_u32(this + 0x424, 0);
    write_f32(this + 0x408, global_5);
    write_f32(this + 0x418, global_5);
    write_u32(this + 0x428, 0);
    write_f32(this + 0x40C, global_5);
    write_f32(this + 0x41C, global_5);
    write_u32(this + 0x42C, 0);
    write_u32(this + 0x3E0, field_4 & 0xF);
    write_f32(stack, fadds(f64::from(global_7), f64::from(fadds(f64::from(global), f64::from(field_ac)))));
    write_f32(stack + 4, fsubs(f64::from(fadds(f64::from(global_2), f64::from(field_b0_2))), f64::from(global_3)));
    write_f32(stack + 8, global_5);
    write_f32(stack + 0xC, fadds(f64::from(global_6), f64::from(field_ac_2)));
    write_f32(stack + 0x10, fadds(f64::from(global_4), f64::from(field_b0)));
    write_f32(stack + 0x14, global_9);
    write_f32(stack + 0x18, fadds(f64::from(global_8), f64::from(fadds(f64::from(global), f64::from(field_ac)))));
    write_f32(stack + 0x1C, fsubs(f64::from(fadds(f64::from(global_2), f64::from(field_b0_2))), f64::from(global_4)));
    write_f32(stack + 0x20, global_9);
    let method_call = platform::guest_fn!(0x8006_4680, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call(0x1B, this as u32, 0, stack as u32, 0, 0, fadds(f64::from(global_2), f64::from(field_b0_2)), fsubs(f64::from(fadds(f64::from(global_2), f64::from(field_b0_2))), f64::from(global_4)), fadds(f64::from(global_3), f64::from(field_ac_2)), fsubs(f64::from(fadds(f64::from(global_2), f64::from(field_b0_2))), f64::from(global_3)), global_5, global_2, fadds(f64::from(global), f64::from(field_ac)), field_b4);
    write_u32(this + 0x438, result);
    let result_2 = call6(0x8006_4680, 0x1C, this as u32, 0, (stack + 0xC) as u32, 0, 0);
    write_u32(this + 0x430, result_2);
    let result_3 = call6(0x8006_4680, 0x1D, this as u32, 0, (stack + 0x18) as u32, 0, 0);
    write_u32(this + 0x434, result_3);
    let pointer = read_u32(0x8042_9D48) as usize;
    write_u8(pointer + 0xBCA, 1);
    let global_10 = read_u32(0x8042_9C94);
    call2(0x8005_C930, global_10, pointer as u32);
    let pointer_2 = read_u32(0x8042_A328) as usize;
    write_u8(pointer_2 + 0x452, 0);
    let pointer_3 = read_u32(0x8042_9D88) as usize;
    write_u32(pointer_3 + 0x20, 1);
    pointer_3 as u32
}

/// Writes fixed values, starting at `+0x3D0`.
///
/// # Original (untabled)
/// - Address: `0x8066FC40` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_3d0_8066fc40(this: usize) {
    write_u32(this + 0x3D0, 0x2D);
    write_u32(this + 0x360, 1);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8066FC60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8066fc60() {
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8066FC70` (`d_basesNP`), 240 bytes.
pub unsafe fn step_through_8066fdb0_8066fc70(this: usize, arg4: u32) -> u32 {
    let field_360 = read_u32(this + 0x360);
    if field_360 != 1 {
        if field_360 == 2 {
            let result = call3(platform::rel(0x8066_FDB0usize), this as u32, arg4, field_360);
            return result;
        }
        if field_360 == 3 {
            let field_3e0 = read_u32(this + 0x3E0);
            if field_3e0 != 3 {
                if field_3e0 != 5 {
                    let result_2 = call3(platform::rel(0x8066_FE80usize), this as u32, arg4, field_360);
                    return result_2;
                }
            }
            let result_3 = call3(platform::rel(0x8066_FF00usize), this as u32, arg4, field_360);
            return result_3;
        }
        if field_360 == 4 {
            let field_3e0_2 = read_u32(this + 0x3E0);
            if field_3e0_2 != 3 {
                if field_3e0_2 != 5 {
                    let object_430 = read_u32(this + 0x430) as usize;
                    let field_c44 = read_u32(object_430 + 0xC44);
                    if field_c44 == 0 {
                        return this as u32;
                    }
                    let result_4 = call3(platform::rel(0x8066_FFB0usize), this as u32, object_430 as u32, field_360);
                    return result_4;
                }
            }
            let object_430_2 = read_u32(this + 0x430) as usize;
            let field_c40 = read_u32(object_430_2 + 0xC40);
            if field_c40 == 0 {
                return this as u32;
            }
            let result_5 = call3(platform::rel(0x8066_FFB0usize), this as u32, object_430_2 as u32, field_360);
            return result_5;
        }
        if field_360 == 5 {
            let field_3e0_3 = read_u32(this + 0x3E0);
            if field_3e0_3 != 3 {
                if field_3e0_3 != 5 {
                    let result_6 = call3(platform::rel(0x8066_FF80usize), this as u32, arg4, field_360);
                    return result_6;
                }
            }
            let result_7 = call3(platform::rel(0x8067_0030usize), this as u32, arg4, field_360);
            return result_7;
        }
        if field_360 == 6 {
            let field_3d0 = read_u32(this + 0x3D0);
            write_u32(this + 0x3D0, field_3d0.wrapping_sub(1));
            if (field_3d0.wrapping_sub(1) as i32) >= 0 {
                return this as u32;
            }
            write_u32(this + 0x360, field_360.wrapping_add(1));
            return this as u32;
        }
        if field_360 == 7 {
            let result_8 = call4(0x8010_2260, 3, 0, 0, 4);
            return result_8;
        }
        return this as u32;
    }
    let result_9 = call3(platform::rel(0x8066_FD60usize), this as u32, arg4, field_360);
    result_9
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80670100` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80670100() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80670110` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_800671b0_80670110(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8006_71B0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80670170` (`d_basesNP`), 292 bytes.
pub unsafe fn step_through_8066f760_80670170() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_9D08usize));
    let global_2 = read_u32(platform::rel(0x807E_9D0Cusize));
    let global_3 = read_u32(platform::rel(0x807E_9D10usize));
    let global_4 = read_u32(platform::rel(0x807E_9D14usize));
    let global_5 = read_u32(platform::rel(0x807E_9D18usize));
    let global_6 = read_u32(platform::rel(0x807E_9D1Cusize));
    let global_7 = read_u32(platform::rel(0x807E_9D20usize));
    let global_8 = read_u32(platform::rel(0x807E_9D24usize));
    let global_9 = read_u32(platform::rel(0x807E_9D28usize));
    write_u32(stack, global);
    write_u32(stack + 4, global_2);
    write_u32(stack + 8, global_3);
    write_u32(stack + 0xC, global_4);
    write_u32(stack + 0x10, global_5);
    write_u32(stack + 0x14, global_6);
    write_u32(stack + 0x18, global_7);
    write_u32(stack + 0x1C, global_8);
    write_u32(stack + 0x20, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x8066_F760usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x807E_9D20u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x8082_99C4u32), platform::rel(0x807E_9D2Cu32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_99D0usize), local_20);
    write_u32(platform::rel(0x8082_99D4usize), local_24);
    write_u32(platform::rel(0x8082_99D8usize), local_28);
    write_u32(platform::rel(0x8082_99DCusize), local_14);
    write_u32(platform::rel(0x8082_99E0usize), local_18);
    write_u32(platform::rel(0x8082_99E4usize), local_1c);
    write_u32(platform::rel(0x8082_99E8usize), local_8);
    write_u32(platform::rel(0x8082_99ECusize), local_c);
    write_u32(platform::rel(0x8082_99F0usize), local_10);
    write_u32(platform::rel(0x8082_99C4usize), platform::rel(0x807E_9D58u32));
    write_u32(platform::rel(0x8082_99F4usize), result);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_3 = method_call(platform::rel(0x8082_99C4u32), platform::rel(0x8067_0300u32), platform::rel(0x8082_99B8u32), platform::rel(0x807E_9D58u32), local_c, local_8, local_1c, local_18);
    result_3
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806702A0` (`d_basesNP`), 88 bytes.
pub unsafe fn destroy_806702a0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80670360` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_80670440_80670360(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x8067_0440usize), field_30);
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
/// - Address: `0x806705B0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806705b0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80670800` (`d_basesNP`), 156 bytes.
pub unsafe fn step_through_800e8160_80670800(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x800E_8160, arg3.wrapping_add(0x6DC), 0xFFFF_FFFF);
        call2(0x8007_F810, arg3.wrapping_add(0x5E0), 0xFFFF_FFFF);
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

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806708A0` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_806708a0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806709D0` (`d_basesNP`), 52 bytes.
pub unsafe fn step_through_80671060_806709d0(arg3: u32) -> u32 {
    call1(platform::rel(0x8067_1060usize), arg3);
    let result_2 = call1(platform::rel(0x806C_3DA0usize), arg3);
    result_2
}

/// Writes fixed values, starting at `+0x870`.
///
/// # Original (untabled)
/// - Address: `0x80670C20` (`d_basesNP`), 92 bytes.
pub unsafe fn reset_870_80670c20(this: usize) {
    write_u32(this + 0x870, platform::rel(0x807E_9E00u32));
    write_u32(this + 0x874, platform::rel(0x807E_9E08u32));
    write_u32(this + 0x878, platform::rel(0x807E_9E18u32));
    write_u32(this + 0x87C, platform::rel(0x807E_9E28u32));
    write_u32(this + 0x880, platform::rel(0x807E_9E34u32));
    write_u32(this + 0x884, platform::rel(0x807E_9E48u32));
    write_u32(this + 0x888, platform::rel(0x807E_9E60u32));
    write_u32(this + 0x88C, platform::rel(0x807E_9E74u32));
    write_u32(this + 0x890, platform::rel(0x807E_9E8Cu32));
    write_u32(this + 0x894, platform::rel(0x807E_9EA0u32));
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80670DA0` (`d_basesNP`), 124 bytes.
pub unsafe fn step_through_80162590_80670da0(this: usize) -> u32 {
    let result = call1(0x8016_2590, this as u32);
    let chosen: u32;
    if result != 0 {
        let field_ac = read_f32(result.wrapping_add(0xAC) as usize);
        let field_348 = u32::from(read_u8(this + 0x348));
        write_f32(this + 0xAC, field_ac);
        write_u32(this + 0x86C, field_348);
        let field_348_2 = u32::from(read_u8(result.wrapping_add(0x348) as usize));
        write_u8(this + 0x348, field_348_2 as u8);
        let field_102 = read_u16(result.wrapping_add(0x102) as usize) as i16 as u32;
        let result_2 = call4(0x8015_F2E0, (this + 0x102) as u32, field_102, 0xA, 0x500);
        let field_100 = read_u16(result.wrapping_add(0x100) as usize) as i16 as u32;
        write_u16(this + 0x100, field_100 as u16);
        let field_104 = read_u16(result.wrapping_add(0x104) as usize) as i16 as u32;
        write_u16(this + 0x104, field_104 as u16);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80670E20` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_80162590_80670e20(this: usize) -> u32 {
    let result = call1(0x8016_2590, this as u32);
    if result != 0 {
        let method_call = platform::guest_fn!(0x8016_8080, fn(u32) -> f32);
        let result_2 = method_call(result.wrapping_add(0x644));
        let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, f32) -> u32);
        method_call((this + 0x584) as u32, result_2);
    }
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    let result_4 = call1(method, (this + 0x544) as u32);
    result_4
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80670E80` (`d_basesNP`), 144 bytes.
pub unsafe fn step_through_80162590_80670e80(arg3: u32) -> f32 {
    let result = call1(0x8016_2590, arg3);
    let object_5f8 = read_u32(result.wrapping_add(0x5F8) as usize) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result_2 = call1(method, object_5f8 as u32);
    let chosen: u32;
    if result_2 == 0 {
        let object_5f8_2 = read_u32(result.wrapping_add(0x5F8) as usize) as usize;
        let vtable_2 = read_u32(object_5f8_2) as usize;
        let method_2 = read_u32(vtable_2 + 0x10) as usize;
        let result_3 = call1(method_2, object_5f8_2 as u32);
        let chosen_2: u32;
        if result_3 == 0 {
            chosen_2 = 0;
        } else {
            chosen_2 = 1;
        }
        chosen = chosen_2;
    } else {
        chosen = 1;
    }
    let chosen_3: f32;
    if chosen != 0 {
        let global = read_f32(platform::rel(0x807C_90F4usize));
        chosen_3 = global;
    } else {
        let global_2 = read_f32(platform::rel(0x807C_90F8usize));
        chosen_3 = global_2;
    }
    chosen_3
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80671110` (`d_basesNP`), 240 bytes.
pub unsafe fn step_through_80162590_80671110(this: usize) -> f32 {
    let result = call1(0x8016_2590, this as u32);
    let object_5f8 = read_u32(result.wrapping_add(0x5F8) as usize) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result_2 = call1(method, object_5f8 as u32);
    let chosen: f32;
    if result_2 != 0 {
        let field_8a0 = read_f32(this + 0x8A0);
        let global = read_f32(platform::rel(0x807C_9080usize));
        let global_2 = read_f32(platform::rel(0x807C_9084usize));
        let field_6c8 = read_f32(this + 0x6C8);
        chosen = (f64::from(field_6c8) * f64::from(fadds(f64::from(global), f64::from((f64::from(field_8a0) * f64::from(fsubs(f64::from(global_2), f64::from(global)))) as f32)))) as f32;
    } else {
        let object_5f8_2 = read_u32(result.wrapping_add(0x5F8) as usize) as usize;
        let vtable_2 = read_u32(object_5f8_2) as usize;
        let method_2 = read_u32(vtable_2 + 0x10) as usize;
        let result_3 = call1(method_2, object_5f8_2 as u32);
        let chosen_2: f32;
        if result_3 != 0 {
            let field_8a0_2 = read_f32(this + 0x8A0);
            let field_6c8_2 = read_f32(this + 0x6C8);
            let global_3 = read_f32(platform::rel(0x807C_9088usize));
            let global_4 = read_f32(platform::rel(0x807C_9084usize));
            chosen_2 = (f64::from(field_6c8_2) * f64::from(fadds(f64::from(global_4), f64::from((f64::from(field_8a0_2) * f64::from(fsubs(f64::from(global_3), f64::from(global_4)))) as f32)))) as f32;
        } else {
            let field_8a0_3 = read_f32(this + 0x8A0);
            let field_6c8_3 = read_f32(this + 0x6C8);
            let global_5 = read_f32(platform::rel(0x807C_908Cusize));
            let global_6 = read_f32(platform::rel(0x807C_9088usize));
            chosen_2 = (f64::from(field_6c8_3) * f64::from(fadds(f64::from(global_6), f64::from((f64::from(field_8a0_3) * f64::from(fsubs(f64::from(global_5), f64::from(global_6)))) as f32)))) as f32;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80671200` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_80671200() -> f32 {
    let global = read_f32(platform::rel(0x807C_909Cusize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80671210` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_80671210() -> f32 {
    let global = read_f32(platform::rel(0x807C_90A0usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80671220` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_80671220() -> f32 {
    let global = read_f32(platform::rel(0x807C_90A4usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80671230` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_80671230() -> f32 {
    let global = read_f32(platform::rel(0x807C_90A8usize));
    global
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80671340` (`d_basesNP`), 312 bytes.
pub unsafe fn step_through_8023a0b0_80671340(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x284) as usize;
    let method_call = platform::guest_fn!(method, fn(u32) -> f32);
    let result = method_call(this as u32);
    let global = read_f32(platform::rel(0x807C_9084usize));
    let chosen: u32;
    if result < global {
        let result_2 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x807E_9EC4u32));
        chosen = result_2;
    } else {
        let result_3 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x807E_9ED0u32));
        chosen = result_3;
    }
    write_u32(stack + 4, chosen);
    call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, (stack + 4) as u32, 0);
    let method_call = platform::guest_fn!(0x8016_8080, fn(u32) -> f32);
    let result_5 = method_call((this + 0x584) as u32);
    let global_2 = read_f32(platform::rel(0x807C_9108usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x544) as u32, (this + 0x584) as u32, global_2);
    let global_3 = read_f32(platform::rel(0x807C_90B8usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x584) as u32, global_3);
    let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, f32) -> u32);
    method_call((this + 0x584) as u32, result_5);
    let global_4 = read_f32(platform::rel(0x807C_90BCusize));
    write_f32(this + 0xE8, global_4);
    let field_83c = read_u32(this + 0x83C);
    write_f32(this + 0xEC, global_4);
    write_f32(this + 0xF0, global_4);
    write_u32(stack, field_83c);
    call5(0x8016_7800, (this + 0x840) as u32, (this + 0x544) as u32, stack as u32, 0, 0);
    let object_544 = read_u32(this + 0x544) as usize;
    let method_2 = read_u32(object_544 + 0x18) as usize;
    call2(method_2, (this + 0x544) as u32, (this + 0x840) as u32);
    let global_5 = read_f32(platform::rel(0x807C_90B8usize));
    let method_call = platform::guest_fn!(0x8016_7B40, fn(u32, u32, f32) -> u32);
    let result_11 = method_call((this + 0x840) as u32, 0, global_5);
    write_u32(this + 0x6F8, 1);
    result_11
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80671480` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80671480() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80671490` (`d_basesNP`), 124 bytes.
pub unsafe fn step_through_8006cde0_80671490(this: usize) {
    let object_840 = read_u32(this + 0x840) as usize;
    let method = read_u32(object_840 + 0x14) as usize;
    call1(method, (this + 0x840) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x370) as usize;
    call1(method_2, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_5 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_5 != 0 {
        let global = read_f32(platform::rel(0x807C_90BCusize));
        write_f32(this + 0xEC, global);
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80671610` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80671610() {
}

/// Calls `0x80671610`.
///
/// # Original (untabled)
/// - Address: `0x80671800` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_80671610_80671800(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x8067_1610usize), arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80671A70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80671a70() {
}

/// Calls `0x806B4F90`.
///
/// # Original (untabled)
/// - Address: `0x80671B80` (`d_basesNP`), 52 bytes.
pub unsafe fn call_806b4f90_80671b80(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_90BCusize));
    let global_2 = read_f32(platform::rel(0x807C_9098usize));
    let global_3 = read_f32(platform::rel(0x807C_9090usize));
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0x114, -global_2);
    write_f32(this + 0xE8, global);
    write_u8(this + 0x8B4, 0);
    let method_call = platform::guest_fn!(platform::rel(0x806B_4F90usize), fn(u32, u32, u32, f32, f32) -> u32);
    let result = method_call(this as u32, platform::rel(0x807D_0000u32), platform::rel(0x807C_9080u32), global_3, -global_2);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80671BC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80671bc0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80671D60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80671d60() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80671F90` (`d_basesNP`), 212 bytes.
pub unsafe fn step_through_8023a0b0_80671f90(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x284) as usize;
    let method_call = platform::guest_fn!(method, fn(u32) -> f32);
    let result = method_call(this as u32);
    let global = read_f32(platform::rel(0x807C_9084usize));
    let chosen: u32;
    if result < global {
        let result_2 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x807E_9EC4u32));
        chosen = result_2;
    } else {
        let result_3 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x807E_9ED0u32));
        chosen = result_3;
    }
    write_u32(stack, chosen);
    call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, stack as u32, 0);
    let global_2 = read_f32(platform::rel(0x807C_913Cusize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x544) as u32, (this + 0x584) as u32, global_2);
    let global_3 = read_f32(platform::rel(0x807C_90B8usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    let result_6 = method_call((this + 0x584) as u32, global_3);
    let global_4 = read_f32(platform::rel(0x807C_90BCusize));
    let global_5 = read_f32(platform::rel(0x807C_90B8usize));
    write_f32(this + 0xE8, global_4);
    write_f32(this + 0xEC, global_4);
    write_f32(this + 0xF0, global_4);
    write_f32(this + 0x8AC, global_5);
    write_f32(this + 0x8B0, global_5);
    write_u32(this + 0x6F8, 1);
    result_6
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80672070` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80672070() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80672080` (`d_basesNP`), 188 bytes.
pub unsafe fn step_through_8006cde0_80672080(this: usize) {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x284) as usize;
    let method_call = platform::guest_fn!(method_2, fn(u32) -> f32);
    let result_4 = method_call(this as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_2 + 0x288) as usize;
    let method_call = platform::guest_fn!(method_3, fn(u32) -> f32);
    let result_5 = method_call(this as u32);
    let field_e0 = read_f32(this + 0xE0);
    let field_6c4 = read_f32(this + 0x6C4);
    write_f32(this + 0xB0, fadds(f64::from(field_6c4), f64::from((f64::from(field_e0) * f64::from((f64::from(result_5) / f64::from(result_4)) as f32)) as f32)));
    let method_call = platform::guest_fn!(0x8007_2BC0, fn(u32, f32, f32) -> u32);
    let result_6 = method_call((this + 0x1EC) as u32, (f64::from(field_e0) * f64::from((f64::from(result_5) / f64::from(result_4)) as f32)) as f32, (f64::from(result_5) / f64::from(result_4)) as f32);
    if result_6 != 0 {
        let global = read_f32(platform::rel(0x807C_90BCusize));
        write_f32(this + 0xEC, global);
    }
}

/// Calls `0x806B59A0`.
///
/// # Original (untabled)
/// - Address: `0x80672140` (`d_basesNP`), 40 bytes.
pub unsafe fn call_806b59a0_80672140(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let field_4 = read_u32(arg5 + 4);
    call2(platform::rel(0x806B_59A0usize), arg3, field_4);
    1
}

/// Calls `0x806B59A0`.
///
/// # Original (untabled)
/// - Address: `0x80672170` (`d_basesNP`), 40 bytes.
pub unsafe fn call_806b59a0_80672170(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let field_4 = read_u32(arg5 + 4);
    call2(platform::rel(0x806B_59A0usize), arg3, field_4);
    1
}

/// Calls `0x806B59A0`.
///
/// # Original (untabled)
/// - Address: `0x806721A0` (`d_basesNP`), 40 bytes.
pub unsafe fn call_806b59a0_806721a0(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let field_4 = read_u32(arg5 + 4);
    call2(platform::rel(0x806B_59A0usize), arg3, field_4);
    1
}

/// Calls `0x806B59A0`.
///
/// # Original (untabled)
/// - Address: `0x806721D0` (`d_basesNP`), 40 bytes.
pub unsafe fn call_806b59a0_806721d0(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let field_4 = read_u32(arg5 + 4);
    call2(platform::rel(0x806B_59A0usize), arg3, field_4);
    1
}

/// Calls `0x806B59A0`.
///
/// # Original (untabled)
/// - Address: `0x80672200` (`d_basesNP`), 40 bytes.
pub unsafe fn call_806b59a0_80672200(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let field_4 = read_u32(arg5 + 4);
    call2(platform::rel(0x806B_59A0usize), arg3, field_4);
    1
}

/// Calls `0x806B59A0`.
///
/// # Original (untabled)
/// - Address: `0x80672230` (`d_basesNP`), 40 bytes.
pub unsafe fn call_806b59a0_80672230(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let field_4 = read_u32(arg5 + 4);
    call2(platform::rel(0x806B_59A0usize), arg3, field_4);
    1
}

/// Calls `0x806B59A0`.
///
/// # Original (untabled)
/// - Address: `0x80672260` (`d_basesNP`), 40 bytes.
pub unsafe fn call_806b59a0_80672260(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let field_4 = read_u32(arg5 + 4);
    call2(platform::rel(0x806B_59A0usize), arg3, field_4);
    1
}

/// Calls `0x806B59A0`.
///
/// # Original (untabled)
/// - Address: `0x80672290` (`d_basesNP`), 40 bytes.
pub unsafe fn call_806b59a0_80672290(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let field_4 = read_u32(arg5 + 4);
    call2(platform::rel(0x806B_59A0usize), arg3, field_4);
    1
}

/// Calls `0x806B59A0`.
///
/// # Original (untabled)
/// - Address: `0x806722C0` (`d_basesNP`), 40 bytes.
pub unsafe fn call_806b59a0_806722c0(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let field_4 = read_u32(arg5 + 4);
    call2(platform::rel(0x806B_59A0usize), arg3, field_4);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806722F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806722f0() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80672300` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_80672300() -> u32 {
    0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80672310` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80672310() {
}

/// Stores 3 fields, starting at `+0x828`.
///
/// # Original (untabled)
/// - Address: `0x80672320` (`d_basesNP`), 28 bytes.
pub unsafe fn copy_into_828_80672320(this: usize, arg4: usize) -> f32 {
    let field_0 = read_f32(arg4);
    let field_4 = read_f32(arg4 + 4);
    let field_8 = read_f32(arg4 + 8);
    write_f32(this + 0x828, field_0);
    write_f32(this + 0x82C, field_4);
    write_f32(this + 0x830, field_8);
    field_4
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80672340` (`d_basesNP`), 80 bytes.
pub unsafe fn step_through_8006a4b0_80672340(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_9D60);
    call3(0x8006_A4B0, stack as u32, arg3.wrapping_add(0xAC), arg3);
    let result_2 = call4(0x8019_8C30, global, 0x542, stack as u32, 0);
    result_2
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80672C40` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80672c40() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8082_9A30u32), platform::rel(0x8067_2BE0u32), 0x28, 6);
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80672D40` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_80672e20_80672d40(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x8067_2E20usize), field_30);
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
/// - Address: `0x80672F90` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80672f90(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80673500` (`d_basesNP`), 124 bytes.
pub unsafe fn step_through_8007fb80_80673500(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x288) as usize;
    let method_call = platform::guest_fn!(method, fn(u32) -> f32);
    let result = method_call(this as u32);
    let global = read_f32(platform::rel(0x807C_918Cusize));
    let field_38f = u32::from(read_u8(this + 0x38F));
    let method_call = platform::guest_fn!(0x8007_FB80, fn(u32, u32, u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x5E0) as u32, this as u32, platform::rel(0x8067_30D0u32), platform::rel(0x8067_3170u32), platform::rel(0x8067_3210u32), 1, field_38f, global, global, result);
    let result_3 = call1(0x8007_F900, (this + 0x5E0) as u32);
    result_3
}

/// Computes a result from memory.
///
/// # Original (untabled)
/// - Address: `0x80673580` (`d_basesNP`), 20 bytes.
pub unsafe fn query_0_80673580(this: usize) -> f32 {
    let field_6c8 = read_f32(this + 0x6C8);
    let global = read_f32(platform::rel(0x807C_9160usize));
    (f64::from(field_6c8) * f64::from(global)) as f32
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806735A0` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_806735a0() -> f32 {
    let global = read_f32(platform::rel(0x807C_9170usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806735B0` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_806735b0() -> f32 {
    let global = read_f32(platform::rel(0x807C_9178usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806735C0` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_806735c0() -> f32 {
    let global = read_f32(platform::rel(0x807C_917Cusize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806735D0` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_806735d0() -> f32 {
    let global = read_f32(platform::rel(0x807C_9180usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806735E0` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_806735e0() -> f32 {
    let global = read_f32(platform::rel(0x807C_9184usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806735F0` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_806735f0() -> f32 {
    let global = read_f32(platform::rel(0x807C_9174usize));
    global
}

/// Calls `0x806B5CE0`.
///
/// # Original (untabled)
/// - Address: `0x80673650` (`d_basesNP`), 124 bytes.
pub unsafe fn call_806b5ce0_80673650(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(platform::rel(0x806B_5CE0usize), this as u32);
    let object_348 = u32::from(read_u8(this + 0x348));
    let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
    write_u32(stack, 0x4330_0000);
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_91C8usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_91C8usize) + 4)));
    write_u32(stack + 4, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    let global_2 = read_f32(platform::rel(0x807C_916Cusize));
    let global_3 = read_f32(platform::rel(0x807C_9164usize));
    write_f32(this + 0xEC, global_2);
    write_f32(this + 0xE8, (f64::from(fsubs(local_8, global)) * f64::from(global_3)) as f32);
    platform::rel(0x807C_9160u32)
}

/// Calls `0x806B5DF0`.
///
/// # Original (untabled)
/// - Address: `0x806736D0` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_806b5df0_806736d0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x806B_5DF0usize), arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806736E0` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8015f470_806736e0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_91C8usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_91C8usize) + 4)));
    let object_348 = u32::from(read_u8(this + 0x348));
    write_u32(stack, 0x4330_0000);
    let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
    let global_2 = read_f32(platform::rel(0x807C_9168usize));
    write_u32(stack + 4, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
    let global_3 = read_f32(platform::rel(0x807C_91D0usize));
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    let method_call = platform::guest_fn!(0x8015_F470, fn(u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0xE8) as u32, platform::rel(0x807D_0000u32), platform::rel(0x807C_9160u32), (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000, (f64::from(fsubs(local_8, global)) * f64::from(global_2)) as f32, global_3, global as f32);
    let result_2 = call1(platform::rel(0x806B_5E00usize), this as u32);
    result_2
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80673770` (`d_basesNP`), 12 bytes.
pub unsafe fn get_0_80673770() -> f32 {
    let global = read_f32(platform::rel(0x807C_91D4usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80673780` (`d_basesNP`), 12 bytes.
pub unsafe fn get_0_80673780() -> f32 {
    let global = read_f32(platform::rel(0x807C_91D8usize));
    global
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80673790` (`d_basesNP`), 160 bytes.
pub unsafe fn step_through_800e8160_80673790(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x800E_8160, arg3.wrapping_add(0x6DC), 0xFFFF_FFFF);
            call2(0x8007_F810, arg3.wrapping_add(0x5E0), 0xFFFF_FFFF);
            if arg3.wrapping_add(0x584) != 0 {
                call2(0x8016_8D80, arg3.wrapping_add(0x584), 0);
            }
            call2(0x8016_9D20, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
            call2(0x8006_9060, arg3.wrapping_add(0x524), 0xFFFF_FFFF);
            call2(0x8009_5130, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x806739D0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_806739d0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8082_9D18u32), platform::rel(0x8067_2BE0u32), 0x28, 6);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806739F0` (`d_basesNP`), 88 bytes.
pub unsafe fn destroy_806739f0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80673AC0` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_80673ba0_80673ac0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x8067_3BA0usize), field_30);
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
/// - Address: `0x80673D10` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80673d10(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80673DF0` (`d_basesNP`), 264 bytes.
pub unsafe fn step_through_80673f50_80673df0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u16(this + 0x3B8, 0);
    write_u32(this + 0x3A4, field_4 & 0xF);
    write_u32(this + 0x3A0, (field_4 >> 4) & 0xF);
    write_u32(this + 0x3AC, (field_4 >> 12) & 0xF);
    write_u32(this + 0x3B4, (field_4 >> 16) & 0xF);
    write_u32(this + 0x3B0, field_4 >> 28);
    if (field_4 >> 4) & 0xF == 0 {
        write_u32(this + 0x3A0, ((field_4 >> 4) & 0xF).wrapping_add(1));
    }
    let field_3a4 = read_u32(this + 0x3A4);
    if field_3a4 == 0 {
        write_u32(this + 0x3A4, field_3a4.wrapping_add(1));
    }
    write_u32(this + 0x3A8, (field_4 >> 8) & 0xF);
    let pointer = read_u32(0x8042_A078) as usize;
    let global = read_u32(0x8042_9D20);
    let field_0 = read_u32(pointer);
    let global_2 = read_u32(0x8042_9D24);
    let field_4_2 = read_u32(pointer + 4);
    write_u32(this + 0x39C, field_4_2 & global_2);
    write_u32(this + 0x398, field_0 & global);
    let chosen: u32;
    if (field_4_2 & global_2) | (field_0 & global) != 0 {
        if (field_4 >> 8) & 0xF == 0 {
            call6(platform::rel(0x8067_3F50usize), this as u32, 0, 1, field_0, field_4_2, (field_4 >> 8) & 0xF);
        } else {
            call6(platform::rel(0x8067_3F50usize), this as u32, 1, 1, field_0, field_4_2, (field_4 >> 8) & 0xF);
            write_u16(this + 0x3B8, 1);
        }
        let field_3b0 = read_u32(this + 0x3B0);
        if field_3b0 == 0 {
            return 1;
        }
        chosen = 2;
    } else {
        chosen = 1;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80673F00` (`d_basesNP`), 72 bytes.
pub unsafe fn step_through_806741e0_80673f00(this: usize) -> u32 {
    call1(platform::rel(0x8067_41E0usize), this as u32);
    let field_3b8 = u32::from(read_u16(this + 0x3B8));
    if field_3b8 == 0 {
        call2(0x8006_4F50, this as u32, 0);
    }
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80674320` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800642b0_80674320(arg3: u32, arg4: u32) {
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
/// - Address: `0x80674380` (`d_basesNP`), 100 bytes.
pub unsafe fn create_80674380() -> u32 {
    let result = call1(0x8016_28C0, 0x588);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_AB38u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x807E_AB38u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
    }
    result
}

/// Calls `0x806744F0`.
///
/// # Original (untabled)
/// - Address: `0x806743F0` (`d_basesNP`), 128 bytes.
pub unsafe fn call_806744f0_806743f0(this: usize) -> u32 {
    call1(platform::rel(0x8067_44F0usize), this as u32);
    let global = read_f32(platform::rel(0x807C_9208usize));
    let global_2 = read_f32(platform::rel(0x807C_920Cusize));
    let global_3 = read_f32(platform::rel(0x807C_9210usize));
    let global_4 = read_f32(0x8042_BB08);
    let global_5 = read_f32(0x8042_BB0C);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, global_2);
    write_f32(this + 0x318, global_3);
    write_f32(this + 0x31C, global_3);
    write_f32(this + 0x328, global_4);
    write_f32(this + 0x32C, global_5);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80674650` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80674650(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80674680` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80674680() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80674690` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80674690() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806746A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806746a0() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806746B0` (`d_basesNP`), 116 bytes.
pub unsafe fn step_through_80169d20_806746b0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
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
/// - Address: `0x80674730` (`d_basesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_80674730() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_ADB8usize));
    let global_2 = read_u32(platform::rel(0x807E_ADC4usize));
    let global_3 = read_u32(platform::rel(0x807E_ADBCusize));
    let global_4 = read_u32(platform::rel(0x807E_ADC0usize));
    let global_5 = read_u32(platform::rel(0x807E_ADC8usize));
    let global_6 = read_u32(platform::rel(0x807E_ADCCusize));
    let global_7 = read_u32(platform::rel(0x807E_ADD0usize));
    let global_8 = read_u32(platform::rel(0x807E_ADD4usize));
    let global_9 = read_u32(platform::rel(0x807E_ADD8usize));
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
    method_call(platform::rel(0x8082_9E58u32), platform::rel(0x807E_ADDCu32), platform::rel(0x807E_ADD0u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_9E58usize), platform::rel(0x807E_AE00u32));
    write_u32(platform::rel(0x8082_9E64usize), local_20);
    write_u32(platform::rel(0x8082_9E68usize), local_24);
    write_u32(platform::rel(0x8082_9E6Cusize), local_28);
    write_u32(platform::rel(0x8082_9E70usize), local_14);
    write_u32(platform::rel(0x8082_9E74usize), local_18);
    write_u32(platform::rel(0x8082_9E78usize), local_1c);
    write_u32(platform::rel(0x8082_9E7Cusize), local_8);
    write_u32(platform::rel(0x8082_9E80usize), local_c);
    write_u32(platform::rel(0x8082_9E84usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x8082_9E58u32), platform::rel(0x8067_4840u32), platform::rel(0x8082_9E48u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806748A0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806748a0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80674930` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80674930(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80674AB0` (`d_basesNP`), 328 bytes.
pub unsafe fn step_through_80064d10_80674ab0(this: usize) -> u32 {
    let global = read_u32(0x8042_9F80);
    let chosen: u32;
    if global & 0x10 != 0 {
        call2(0x8006_4D10, this as u32, 1);
        chosen = 0;
    } else {
        call1(platform::rel(0x8067_4C00usize), this as u32);
        let global_2 = read_f32(platform::rel(0x807C_9248usize));
        write_f32(this + 0xDC, global_2);
        write_f32(this + 0xE0, global_2);
        write_f32(this + 0xE4, global_2);
        call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x807C_9218u32));
        call1(0x8008_C330, (this + 0x148) as u32);
        let global_3 = read_f32(platform::rel(0x807C_924Cusize));
        let global_4 = read_f32(platform::rel(0x807C_9250usize));
        let global_5 = read_f32(platform::rel(0x807C_9254usize));
        let global_6 = read_f32(0x8042_BB08);
        let global_7 = read_f32(0x8042_BB0C);
        let global_8 = read_f32(platform::rel(0x807C_9248usize));
        write_f32(this + 0x320, global_3);
        write_f32(this + 0x324, global_4);
        write_f32(this + 0x318, global_5);
        write_f32(this + 0x31C, global_5);
        write_f32(this + 0x328, global_6);
        write_f32(this + 0x32C, global_7);
        write_f32(this + 0xD0, global_3);
        write_f32(this + 0xD4, global_4);
        write_f32(this + 0xD8, global_3);
        write_u16(this + 0x102, 0xC000);
        write_u32(this + 0x4D4, 0xFFFF_FFFF);
        write_f32(this + 0x4D8, global_8);
        let method_call = platform::guest_fn!(platform::rel(0x8067_5090usize), fn(u32, u32, f32, f32, f32, f32, f32) -> u32);
        method_call(this as u32, 0xFFFF_C000, global_7, global_6, global_5, global_4, global_3);
        let global_9 = read_f32(platform::rel(0x807C_9258usize));
        let field_b0 = read_f32(this + 0xB0);
        let field_ac = read_f32(this + 0xAC);
        let field_38f = u32::from(read_u8(this + 0x38F));
        let method_call = platform::guest_fn!(0x8007_5270, fn(u32, u32, f32, f32) -> u32);
        let result_6 = method_call(field_38f, 0, field_ac, fadds(f64::from(global_9), f64::from(field_b0)));
        if result_6 == 1 {
            let object_394 = read_u32(this + 0x394) as usize;
            let method = read_u32(object_394 + 0x18) as usize;
            call2(method, (this + 0x394) as u32, platform::rel(0x8082_9F18u32));
        } else {
            let object_394_2 = read_u32(this + 0x394) as usize;
            let method_2 = read_u32(object_394_2 + 0x18) as usize;
            call2(method_2, (this + 0x394) as u32, platform::rel(0x8082_9E98u32));
        }
        chosen = 1;
    }
    chosen
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80674D90` (`d_basesNP`), 112 bytes.
pub unsafe fn step_through_80675040_80674d90(this: usize) -> u32 {
    let field_38d = u32::from(read_u8(this + 0x38D));
    if (field_38d as i8 as u32) != 0xFFFF_FFFF {
        call1(platform::rel(0x8067_5040usize), this as u32);
    }
    call1(platform::rel(0x8067_4F90usize), this as u32);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x8067_4E50usize), this as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80674E30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80674e30() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80674E40` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80674e40() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80675810` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80675810() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80675950` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80675950() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80675AE0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80675ae0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80675C00` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80675c00() {
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80675CC0` (`d_basesNP`), 156 bytes.
pub unsafe fn step_through_801676a0_80675cc0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_76A0, arg3.wrapping_add(0x49C), 0xFFFF_FFFF);
        call2(0x8016_6A70, arg3.wrapping_add(0x46C), 0xFFFF_FFFF);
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

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80675D60` (`d_basesNP`), 824 bytes.
pub unsafe fn step_through_8015f7c0_80675d60() -> u32 {
    // The original's frame of 0xb0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 42]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_AF88usize));
    let global_2 = read_u32(platform::rel(0x807E_AF8Cusize));
    let global_3 = read_u32(platform::rel(0x807E_AF90usize));
    let global_4 = read_u32(platform::rel(0x807E_AF94usize));
    let global_5 = read_u32(platform::rel(0x807E_AF98usize));
    let global_6 = read_u32(platform::rel(0x807E_AF9Cusize));
    let global_7 = read_u32(platform::rel(0x807E_AFA0usize));
    let global_8 = read_u32(platform::rel(0x807E_AFA4usize));
    let global_9 = read_u32(platform::rel(0x807E_AFA8usize));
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
    method_call(platform::rel(0x8082_9E98u32), platform::rel(0x807E_B018u32), platform::rel(0x807E_AFA0u32), global_8, global_7, global_6, global_5, global_4);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_9E98usize), platform::rel(0x807E_B0A0u32));
    write_u32(platform::rel(0x8082_9EA4usize), local_8c);
    write_u32(platform::rel(0x8082_9EA8usize), local_90);
    write_u32(platform::rel(0x8082_9EACusize), local_94);
    write_u32(platform::rel(0x8082_9EB0usize), local_80);
    write_u32(platform::rel(0x8082_9EB4usize), local_84);
    write_u32(platform::rel(0x8082_9EB8usize), local_88);
    write_u32(platform::rel(0x8082_9EBCusize), local_74);
    write_u32(platform::rel(0x8082_9EC0usize), local_78);
    write_u32(platform::rel(0x8082_9EC4usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_9E98u32), platform::rel(0x8067_60A0u32), platform::rel(0x8082_9E88u32), local_78, local_74, local_88, local_84, local_80);
    let global_10 = read_u32(platform::rel(0x807E_AFACusize));
    let global_11 = read_u32(platform::rel(0x807E_AFB0usize));
    let global_12 = read_u32(platform::rel(0x807E_AFB4usize));
    let global_13 = read_u32(platform::rel(0x807E_AFB8usize));
    let global_14 = read_u32(platform::rel(0x807E_AFBCusize));
    let global_15 = read_u32(platform::rel(0x807E_AFC0usize));
    let global_16 = read_u32(platform::rel(0x807E_AFC4usize));
    let global_17 = read_u32(platform::rel(0x807E_AFC8usize));
    let global_18 = read_u32(platform::rel(0x807E_AFCCusize));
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
    method_call(platform::rel(0x8082_9ED8u32), platform::rel(0x807E_B038u32), platform::rel(0x807E_AFC4u32), global_17, global_16, global_15, global_14, global_13);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_9ED8usize), platform::rel(0x807E_B0A0u32));
    write_u32(platform::rel(0x8082_9EE4usize), local_68);
    write_u32(platform::rel(0x8082_9EE8usize), local_6c);
    write_u32(platform::rel(0x8082_9EECusize), local_70);
    write_u32(platform::rel(0x8082_9EF0usize), local_5c);
    write_u32(platform::rel(0x8082_9EF4usize), local_60);
    write_u32(platform::rel(0x8082_9EF8usize), local_64);
    write_u32(platform::rel(0x8082_9EFCusize), local_50);
    write_u32(platform::rel(0x8082_9F00usize), local_54);
    write_u32(platform::rel(0x8082_9F04usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_9ED8u32), platform::rel(0x8067_60A0u32), platform::rel(0x8082_9EC8u32), local_54, local_50, local_64, local_60, local_5c);
    let global_19 = read_u32(platform::rel(0x807E_AFD0usize));
    let global_20 = read_u32(platform::rel(0x807E_AFD4usize));
    let global_21 = read_u32(platform::rel(0x807E_AFD8usize));
    let global_22 = read_u32(platform::rel(0x807E_AFDCusize));
    let global_23 = read_u32(platform::rel(0x807E_AFE0usize));
    let global_24 = read_u32(platform::rel(0x807E_AFE4usize));
    let global_25 = read_u32(platform::rel(0x807E_AFE8usize));
    let global_26 = read_u32(platform::rel(0x807E_AFECusize));
    let global_27 = read_u32(platform::rel(0x807E_AFF0usize));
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
    method_call(platform::rel(0x8082_9F18u32), platform::rel(0x807E_B058u32), platform::rel(0x807E_AFE8u32), global_26, global_25, global_24, global_23, global_22);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_9F18usize), platform::rel(0x807E_B0A0u32));
    write_u32(platform::rel(0x8082_9F24usize), local_44);
    write_u32(platform::rel(0x8082_9F28usize), local_48);
    write_u32(platform::rel(0x8082_9F2Cusize), local_4c);
    write_u32(platform::rel(0x8082_9F30usize), local_38);
    write_u32(platform::rel(0x8082_9F34usize), local_3c);
    write_u32(platform::rel(0x8082_9F38usize), local_40);
    write_u32(platform::rel(0x8082_9F3Cusize), local_2c);
    write_u32(platform::rel(0x8082_9F40usize), local_30);
    write_u32(platform::rel(0x8082_9F44usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_9F18u32), platform::rel(0x8067_60A0u32), platform::rel(0x8082_9F08u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_28 = read_u32(platform::rel(0x807E_AFF4usize));
    let global_29 = read_u32(platform::rel(0x807E_AFF8usize));
    let global_30 = read_u32(platform::rel(0x807E_AFFCusize));
    let global_31 = read_u32(platform::rel(0x807E_B000usize));
    let global_32 = read_u32(platform::rel(0x807E_B004usize));
    let global_33 = read_u32(platform::rel(0x807E_B008usize));
    let global_34 = read_u32(platform::rel(0x807E_B00Cusize));
    let global_35 = read_u32(platform::rel(0x807E_B010usize));
    let global_36 = read_u32(platform::rel(0x807E_B014usize));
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
    method_call(platform::rel(0x8082_9F58u32), platform::rel(0x807E_B07Cu32), platform::rel(0x807E_B00Cu32), global_35, global_34, global_33, global_32, global_31);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_9F58usize), platform::rel(0x807E_B0A0u32));
    write_u32(platform::rel(0x8082_9F64usize), local_20);
    write_u32(platform::rel(0x8082_9F68usize), local_24);
    write_u32(platform::rel(0x8082_9F6Cusize), local_28);
    write_u32(platform::rel(0x8082_9F70usize), local_14);
    write_u32(platform::rel(0x8082_9F74usize), local_18);
    write_u32(platform::rel(0x8082_9F78usize), local_1c);
    write_u32(platform::rel(0x8082_9F7Cusize), global_28);
    write_u32(platform::rel(0x8082_9F80usize), local_c);
    write_u32(platform::rel(0x8082_9F84usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_8 = method_call(platform::rel(0x8082_9F58u32), platform::rel(0x8067_60A0u32), platform::rel(0x8082_9F48u32), local_c, global_28, local_1c, local_18, local_14);
    result_8
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80676100` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80676100(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80676190` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80676190(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80676310` (`d_basesNP`), 12 bytes.
pub unsafe fn get_0_80676310() -> f32 {
    let global = read_f32(platform::rel(0x807C_928Cusize));
    global
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80676320` (`d_basesNP`), 284 bytes.
pub unsafe fn step_through_80061820_80676320(this: usize) -> u32 {
    let result = call1(0x8006_1820, this as u32);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xF0) as usize;
        let method_call = platform::guest_fn!(method, fn(u32) -> f32);
        let result_2 = method_call(this as u32);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let global = read_f32(platform::rel(0x807C_9290usize));
        let method_2 = read_u32(object_60_2 + 0xF0) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32) -> f32);
        let result_3 = method_call(this as u32);
        let global_2 = read_f32(platform::rel(0x807C_9290usize));
        let global_3 = read_f32(platform::rel(0x807C_9288usize));
        write_f32(this + 0x320, global_3);
        write_f32(this + 0x324, global_3);
        write_f32(this + 0x318, (f64::from(global_2) * f64::from(result_3)) as f32);
        write_f32(this + 0x31C, (f64::from(global) * f64::from(result_2)) as f32);
        let object_404 = read_u32(this + 0x404) as usize;
        let method_3 = read_u32(object_404 + 8) as usize;
        let method_call = platform::guest_fn!(method_3, fn(u32, u32, u32, f32, f32) -> u32);
        method_call((this + 0x404) as u32, (this + 0x3E8) as u32, 2, (f64::from(global_2) * f64::from(result_3)) as f32, global_2);
        let result_5 = call1(0x8006_1950, this as u32);
        if result_5 == 0 {
            let object_394 = read_u32(this + 0x394) as usize;
            let method_4 = read_u32(object_394 + 0x18) as usize;
            call2(method_4, (this + 0x394) as u32, 0x8035_5CD0);
        } else {
            call1(platform::rel(0x8067_62A0usize), this as u32);
            let object_394_2 = read_u32(this + 0x394) as usize;
            let method_5 = read_u32(object_394_2 + 0x18) as usize;
            call2(method_5, (this + 0x394) as u32, 0x8035_5D0C);
        }
        chosen = 1;
    }
    chosen
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80676440` (`d_basesNP`), 116 bytes.
pub unsafe fn step_through_800618f0_80676440(this: usize) -> u32 {
    let field_3d0 = read_u32(this + 0x3D0);
    if field_3d0 != 0 {
        let result = call1(0x8006_18F0, this as u32);
        if result != 0 {
            let object_394 = read_u32(this + 0x394) as usize;
            let method = read_u32(object_394 + 0x10) as usize;
            call1(method, (this + 0x394) as u32);
            call1(platform::rel(0x8067_62A0usize), this as u32);
            return 1;
        }
        call2(0x8006_4D10, this as u32, 1);
    } else {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394_2 + 0x10) as usize;
        call1(method_2, (this + 0x394) as u32);
        call1(platform::rel(0x8067_62A0usize), this as u32);
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x806764C0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_806764c0(this: usize) -> u32 {
    let object_404 = read_u32(this + 0x404) as usize;
    let method = read_u32(object_404 + 0x10) as usize;
    let result = call1(method, (this + 0x404) as u32);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x806764D0` (`d_basesNP`), 148 bytes.
pub unsafe fn create_806764d0() -> u32 {
    let result = call1(0x8016_28C0, 0x658);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_B270u32));
        write_u32(result.wrapping_add(0x3D0) as usize, platform::rel(0x807E_B350u32));
        write_u32(result.wrapping_add(0x3D4) as usize, result);
        call2(0x8006_9020, result.wrapping_add(0x3D8), platform::rel(0x807E_B350u32));
        write_u32(result.wrapping_add(0x3F4) as usize, 0);
        call5(0x802D_C9A0, result.wrapping_add(0x3F8), 0x8016_9CD0, 0x8016_9D20, 0x40, 3);
        call1(0x8007_F7A0, result.wrapping_add(0x4D4));
    }
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80676570` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_80676570(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806769D0` (`d_basesNP`), 80 bytes.
pub unsafe fn step_through_8007fda0_806769d0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(0x8007_FDA0, (this + 0x4D4) as u32);
    call1(platform::rel(0x8067_71C0usize), this as u32);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80676D70` (`d_basesNP`), 148 bytes.
pub unsafe fn step_through_8023b300_80676d70(this: usize, _arg4: u32, arg5: u32, arg6: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_B300, arg6, _arg4);
    let field_8 = read_u32(result.wrapping_add(8) as usize);
    let chosen: u32;
    if field_8 != 0 {
        chosen = result.wrapping_add(field_8);
    } else {
        chosen = 0;
    }
    let result_2 = call2(0x802E_1AB4, chosen, platform::rel(0x807E_B1F4u32));
    let chosen_2: u32;
    if result_2 == 0 {
        let object_4 = read_u32(this + 4) as usize;
        let global = read_f32(platform::rel(0x807C_92C4usize));
        let field_5d4 = read_f32(object_4 + 0x5D4);
        let field_5d0 = read_f32(object_4 + 0x5D0);
        write_f32(stack, field_5d0);
        write_f32(stack + 4, field_5d4);
        write_f32(stack + 8, global);
        let method_call = platform::guest_fn!(0x8024_1A00, fn(u32, u32, u32, f32, f32) -> u32);
        let result_3 = method_call(arg5, stack as u32, object_4 as u32, field_5d4, field_5d0);
        chosen_2 = result_3;
    } else {
        chosen_2 = result_2;
    }
    chosen_2
}

/// Writes fixed values, starting at `+0x630`.
///
/// # Original (untabled)
/// - Address: `0x80677370` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_630_80677370(this: usize) {
    write_u32(this + 0x630, 0x1E);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80677380` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80677380() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80677410` (`d_basesNP`), 140 bytes.
pub unsafe fn step_through_8007f810_80677410(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x4D4), 0xFFFF_FFFF);
        call4(0x802D_CA98, arg3.wrapping_add(0x3F8), 0x8016_9D20, 0x40, 3);
        call2(0x8006_9060, arg3.wrapping_add(0x3D8), 0xFFFF_FFFF);
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806774A0` (`d_basesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_806774a0() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_B380usize));
    let global_2 = read_u32(platform::rel(0x807E_B38Cusize));
    let global_3 = read_u32(platform::rel(0x807E_B384usize));
    let global_4 = read_u32(platform::rel(0x807E_B388usize));
    let global_5 = read_u32(platform::rel(0x807E_B390usize));
    let global_6 = read_u32(platform::rel(0x807E_B394usize));
    let global_7 = read_u32(platform::rel(0x807E_B398usize));
    let global_8 = read_u32(platform::rel(0x807E_B39Cusize));
    let global_9 = read_u32(platform::rel(0x807E_B3A0usize));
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
    method_call(platform::rel(0x8082_9F98u32), platform::rel(0x807E_B3A4u32), platform::rel(0x807E_B398u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_9F98usize), platform::rel(0x807E_B3C4u32));
    write_u32(platform::rel(0x8082_9FA4usize), local_20);
    write_u32(platform::rel(0x8082_9FA8usize), local_24);
    write_u32(platform::rel(0x8082_9FACusize), local_28);
    write_u32(platform::rel(0x8082_9FB0usize), local_14);
    write_u32(platform::rel(0x8082_9FB4usize), local_18);
    write_u32(platform::rel(0x8082_9FB8usize), local_1c);
    write_u32(platform::rel(0x8082_9FBCusize), local_8);
    write_u32(platform::rel(0x8082_9FC0usize), local_c);
    write_u32(platform::rel(0x8082_9FC4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x8082_9F98u32), platform::rel(0x8067_75B0u32), platform::rel(0x8082_9F88u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80677610` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80677610(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806776A0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806776a0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80677780` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80677780() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80677790` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80677790() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806777A0` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800642b0_806777a0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80677800` (`d_basesNP`), 100 bytes.
pub unsafe fn create_80677800() -> u32 {
    let result = call1(0x8016_28C0, 0x3F8);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_B530u32));
        call2(0x8006_9020, result.wrapping_add(0x394), platform::rel(0x807E_B530u32));
        write_u32(result.wrapping_add(0x3B0) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x3B4));
    }
    result
}

/// Calls `0x8013F100`.
///
/// # Original (untabled)
/// - Address: `0x80677920` (`d_basesNP`), 80 bytes.
pub unsafe fn call_8013f100_80677920(this: usize, arg4: usize) -> u32 {
    let object_4 = read_u32(arg4 + 4) as usize;
    let field_38c = u32::from(read_u8(object_4 + 0x38C));
    let chosen: u32;
    if field_38c == 1 {
        let object_4_2 = read_u32(this + 4) as usize;
        let result = call2(0x8013_F100, object_4 as u32, object_4 as u32);
        if result != 0 {
            write_u8(object_4_2 + 0x3F4, 1);
        }
        chosen = result;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80677AF0` (`d_basesNP`), 108 bytes.
pub unsafe fn step_through_801c0bd0_80677af0(this: usize) -> u32 {
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_ac, field_b0, field_b4);
    call2(0x8016_A170, (this + 0x3B4) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x3B4) as u32, (this + 0xDC) as u32);
    let object_3b4 = read_u32(this + 0x3B4) as usize;
    let method = read_u32(object_3b4 + 0x14) as usize;
    call1(method, (this + 0x3B4) as u32);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80677B60` (`d_basesNP`), 116 bytes.
pub unsafe fn step_through_80169d20_80677b60(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_9D20, arg3.wrapping_add(0x3B4), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x394), 0xFFFF_FFFF);
        call2(0x8006_42B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80677BE0` (`d_basesNP`), 76 bytes.
pub unsafe fn create_80677be0() -> u32 {
    let result = call1(0x8016_28C0, 0x398);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_B614u32));
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80677C30` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800642b0_80677c30(arg3: u32, arg4: u32) {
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
/// - Address: `0x80677C90` (`d_basesNP`), 76 bytes.
pub unsafe fn create_80677c90() -> u32 {
    let result = call1(0x8016_28C0, 0x398);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_B6F4u32));
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80677CE0` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800642b0_80677ce0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80677D40` (`d_basesNP`), 132 bytes.
pub unsafe fn create_80677d40() -> u32 {
    let result = call1(0x8016_28C0, 0x538);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_B7F8u32));
        call2(0x8006_9020, result.wrapping_add(0x3D0), platform::rel(0x807E_B7F8u32));
        write_u32(result.wrapping_add(0x3EC) as usize, 0);
        call5(0x802D_C9A0, result.wrapping_add(0x3F0), 0x8016_A2F0, 0x8016_A340, 0xC, 0xF);
        call1(0x800D_B130, result.wrapping_add(0x4CC));
    }
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80678470` (`d_basesNP`), 676 bytes.
pub unsafe fn step_through_80677dd0_80678470(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(0x8042_BB0C);
    let global_2 = read_f32(0x8042_BB08);
    let global_3 = read_f32(platform::rel(0x807C_93C4usize));
    let field_4 = read_u32(this + 4);
    let global_4 = read_f32(platform::rel(0x807C_93C0usize));
    write_f32(this + 0xB4, global_4);
    write_u32(this + 0x4A4, 0);
    write_f32(stack, global);
    write_f32(stack + 4, global);
    write_f32(stack + 8, fadds(f64::from(global_3), f64::from(global_2)));
    write_f32(stack + 0xC, fadds(f64::from(global_3), f64::from(global_2)));
    write_f32(this + 0x338, global);
    write_f32(this + 0x33C, global);
    write_f32(this + 0x340, fadds(f64::from(global_3), f64::from(global_2)));
    write_f32(this + 0x344, fadds(f64::from(global_3), f64::from(global_2)));
    let chosen: u32;
    if (field_4 >> 4) & 0xF == 0 {
        chosen = 8;
    } else {
        chosen = (field_4 >> 4) & 0xF;
    }
    write_u32(stack + 0x14, chosen);
    let global_5 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_93A8usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_93A8usize) + 4)));
    write_u32(stack + 0x10, 0x4330_0000);
    let field_4_2 = read_u32(this + 4);
    let local_18 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    let global_6 = read_f32(platform::rel(0x807C_93C0usize));
    let global_7 = read_f32(platform::rel(0x807C_93C8usize));
    write_f32(this + 0x4AC, (f64::from((f64::from(global_6) * f64::from(fsubs(local_18, global_5))) as f32) * f64::from(global_7)) as f32);
    let chosen_2: u32;
    if field_4_2 & 0xF == 0 {
        chosen_2 = 8;
    } else {
        chosen_2 = field_4_2 & 0xF;
    }
    write_u32(stack + 0x1C, chosen_2);
    let global_8 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_93A8usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_93A8usize) + 4)));
    write_u32(stack + 0x18, 0x4330_0000);
    let global_9 = read_f32(platform::rel(0x807C_93C0usize));
    let local_20 = f64::from_bits((u64::from(read_u32(stack + 0x18)) << 32) | u64::from(read_u32(stack + 0x18 + 4)));
    let global_10 = read_f32(platform::rel(0x807C_93C8usize));
    write_f32(this + 0x4B0, (f64::from((f64::from(global_9) * f64::from(fsubs(local_20, global_8))) as f32) * f64::from(global_10)) as f32);
    let chosen_3: u32;
    if chosen > chosen_2 {
        chosen_3 = chosen;
    } else {
        chosen_3 = chosen_2;
    }
    let method_call = platform::guest_fn!(platform::rel(0x8067_7DD0usize), fn(u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call(this as u32, chosen_3, 0x8043_0000, chosen, (f64::from(global_9) * f64::from(fsubs(local_20, global_8))) as f32, fsubs(local_20, global_8), global_8 as f32);
    let field_4_3 = read_u32(this + 4);
    let global_11 = read_f32(platform::rel(0x807C_93CCusize));
    write_u32(stack + 0x24, (field_4_3 >> 8) & 0xF);
    let global_12 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_93A8usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_93A8usize) + 4)));
    write_u32(stack + 0x20, 0x4330_0000);
    let global_13 = read_f32(platform::rel(0x807C_93C0usize));
    let local_28 = f64::from_bits((u64::from(read_u32(stack + 0x20)) << 32) | u64::from(read_u32(stack + 0x20 + 4)));
    let global_14 = read_f32(platform::rel(0x807C_93B4usize));
    let global_15 = read_f32(platform::rel(0x807C_93D0usize));
    let global_16 = read_f32(platform::rel(0x807C_93D4usize));
    write_f32(this + 0x4C0, (f64::from(global_13) * f64::from(fsubs(local_28, global_12))) as f32);
    let method_call = platform::guest_fn!(0x800D_B180, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x4CC) as u32, this as u32, 0, 1, 0, global_11, global_14, global_11, global_15, global_16, fsubs(local_28, global_12));
    write_u8(this + 0x513, 0xA);
    write_u32(this + 0x508, 0xD80);
    call1(0x800D_AE80, (this + 0x4CC) as u32);
    let field_4_4 = read_u32(this + 4);
    write_u8(this + 0x52E, ((field_4_4 >> 12) & 1) as u8);
    write_u8(this + 0x52F, (field_4_4 >> 28) as u8);
    if field_4_4 >> 28 != 0 {
        let global_17 = read_f32(platform::rel(0x807C_93CCusize));
        let global_18 = read_f32(platform::rel(0x807C_93D8usize));
        let global_19 = read_f32(platform::rel(0x807C_93DCusize));
        let field_b0 = read_f32(this + 0xB0);
        write_f32(this + 0xDC, global_17);
        write_f32(this + 0xE0, global_18);
        write_f32(this + 0xE4, global_19);
        write_f32(this + 0x4C4, field_b0);
        let method_call = platform::guest_fn!(platform::rel(0x8067_8060usize), fn(u32, f32, f32, f32) -> u32);
        let result_4 = method_call(this as u32, global_19, global_18, global_17);
        if result_4 != 0 {
            let global_20 = read_f32(platform::rel(0x807C_93B0usize));
            let field_dc = read_f32(this + 0xDC);
            let global_21 = read_f32(platform::rel(0x807C_93B4usize));
            write_f32(this + 0x4C8, fadds(f64::from((f64::from(global_20) * f64::from(field_dc)) as f32), f64::from(global_21)));
            return 1;
        }
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x18) as usize;
        call2(method, (this + 0x394) as u32, platform::rel(0x8082_A0D8u32));
    } else {
        if (field_4_4 >> 12) & 1 != 0 {
            let field_b0_2 = read_f32(this + 0xB0);
            let field_4c0 = read_f32(this + 0x4C0);
            let field_4ac = read_f32(this + 0x4AC);
            let global_22 = read_f32(platform::rel(0x807C_93D8usize));
            let global_23 = read_f32(platform::rel(0x807C_93DCusize));
            write_f32(this + 0xDC, field_4ac);
            write_f32(this + 0xE0, global_22);
            write_f32(this + 0xE4, global_23);
            write_f32(this + 0x4B4, field_b0_2);
            write_f32(this + 0x4B8, fsubs(f64::from(field_b0_2), f64::from(field_4c0)));
            let object_394_2 = read_u32(this + 0x394) as usize;
            let method_2 = read_u32(object_394_2 + 0x18) as usize;
            let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32, f32, f32, f32) -> u32);
            method_call((this + 0x394) as u32, platform::rel(0x8082_A058u32), field_b0_2, global_23, global_22, field_4ac);
        } else {
            let field_b0_3 = read_f32(this + 0xB0);
            let field_4c0_2 = read_f32(this + 0x4C0);
            let field_4b0 = read_f32(this + 0x4B0);
            let global_24 = read_f32(platform::rel(0x807C_93D8usize));
            let global_25 = read_f32(platform::rel(0x807C_93DCusize));
            write_f32(this + 0xDC, field_4b0);
            write_f32(this + 0xE0, global_24);
            write_f32(this + 0xE4, global_25);
            write_f32(this + 0x4B4, fadds(f64::from(field_b0_3), f64::from(field_4c0_2)));
            write_f32(this + 0x4B8, field_b0_3);
            let object_394_3 = read_u32(this + 0x394) as usize;
            let method_3 = read_u32(object_394_3 + 0x18) as usize;
            let method_call = platform::guest_fn!(method_3, fn(u32, u32, f32, f32, f32, f32) -> u32);
            method_call((this + 0x394) as u32, platform::rel(0x8082_9FD8u32), field_b0_3, global_25, global_24, field_4b0);
        }
    }
    let global_26 = read_f32(platform::rel(0x807C_93B0usize));
    let field_dc_2 = read_f32(this + 0xDC);
    let global_27 = read_f32(platform::rel(0x807C_93B4usize));
    write_f32(this + 0x4C8, fadds(f64::from((f64::from(global_26) * f64::from(field_dc_2)) as f32), f64::from(global_27)));
    1
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80678720` (`d_basesNP`), 160 bytes.
pub unsafe fn step_through_80064f50_80678720(this: usize) -> u32 {
    let field_52f = u32::from(read_u8(this + 0x52F));
    if field_52f == 0 {
        let result = call2(0x8006_4F50, this as u32, 0);
        if result == 0 {
            let object_394 = read_u32(this + 0x394) as usize;
            let method = read_u32(object_394 + 0x10) as usize;
            call1(method, (this + 0x394) as u32);
            let field_52d = u32::from(read_u8(this + 0x52D));
            if field_52d != 0 {
                call2(0x8006_4D10, this as u32, 1);
            } else {
                call1(platform::rel(0x8067_8400usize), this as u32);
                let object_4cc = read_u32(this + 0x4CC) as usize;
                let method_2 = read_u32(object_4cc + 0xC) as usize;
                call1(method_2, (this + 0x4CC) as u32);
            }
            return 1;
        }
    } else {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_3 = read_u32(object_394_2 + 0x10) as usize;
        call1(method_3, (this + 0x394) as u32);
        let field_52d_2 = u32::from(read_u8(this + 0x52D));
        if field_52d_2 != 0 {
            call2(0x8006_4D10, this as u32, 1);
        } else {
            call1(platform::rel(0x8067_8400usize), this as u32);
            let object_4cc_2 = read_u32(this + 0x4CC) as usize;
            let method_4 = read_u32(object_4cc_2 + 0xC) as usize;
            call1(method_4, (this + 0x4CC) as u32);
        }
    }
    1
}

/// Calls `0x800DAED0`.
///
/// # Original (untabled)
/// - Address: `0x80678950` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_800daed0_80678950(arg3: u32) -> u32 {
    call1(0x800D_AED0, arg3.wrapping_add(0x4CC));
    1
}

/// Stores 4 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80678980` (`d_basesNP`), 120 bytes.
pub unsafe fn copy_into_e8_80678980(this: usize) -> f32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_93A0usize));
    let field_4c0 = read_f32(this + 0x4C0);
    let field_4ac = read_f32(this + 0x4AC);
    let global_2 = read_f32(platform::rel(0x807C_93CCusize));
    let field_4b0 = read_f32(this + 0x4B0);
    write_u32(stack + 8, 0x4330_0000);
    let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_93E8usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_93E8usize) + 4)));
    write_f32(this + 0xE8, global_2);
    write_f32(this + 0xEC, global);
    write_u32(stack + 4, fctiwz((f64::from(field_4c0) / f64::from(global)) as f32));
    let local_c = read_u32(stack + 4);
    write_f32(this + 0xF0, global_2);
    write_u32(stack + 0xC, local_c ^ 0x8000_0000);
    let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    write_f32(this + 0x4BC, (f64::from((fsubs(f64::from(field_4ac), f64::from(field_4b0))).abs()) / f64::from(fsubs(local_10, global_3))) as f32);
    global_3 as f32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80678A00` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80678a00() {
}

/// Stores 3 fields, starting at `+0x4A8`.
///
/// # Original (untabled)
/// - Address: `0x80678AC0` (`d_basesNP`), 28 bytes.
pub unsafe fn copy_into_4a8_80678ac0(this: usize) -> f32 {
    let field_4b4 = read_f32(this + 0x4B4);
    let field_4ac = read_f32(this + 0x4AC);
    write_u16(this + 0x4A8, 0x78);
    write_f32(this + 0xB0, field_4b4);
    write_f32(this + 0xDC, field_4ac);
    field_4b4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80678AE0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80678ae0() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80678AF0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_18_80678af0(this: usize) -> u32 {
    let field_4a8 = read_u16(this + 0x4A8) as i16 as u32;
    write_u16(this + 0x4A8, field_4a8.wrapping_sub(1) as u16);
    if (field_4a8.wrapping_sub(1) as i16 as u32) != 0 {
        return this as u32;
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call2(method, (this + 0x394) as u32, platform::rel(0x8082_A058u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80678BA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80678ba0() {
}

/// Stores 3 fields, starting at `+0x4A8`.
///
/// # Original (untabled)
/// - Address: `0x80678C60` (`d_basesNP`), 28 bytes.
pub unsafe fn copy_into_4a8_80678c60(this: usize) -> f32 {
    let field_4b8 = read_f32(this + 0x4B8);
    let field_4b0 = read_f32(this + 0x4B0);
    write_u16(this + 0x4A8, 0x78);
    write_f32(this + 0xB0, field_4b8);
    write_f32(this + 0xDC, field_4b0);
    field_4b8
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80678C80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80678c80() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80678C90` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_18_80678c90(this: usize) -> u32 {
    let field_4a8 = read_u16(this + 0x4A8) as i16 as u32;
    write_u16(this + 0x4A8, field_4a8.wrapping_sub(1) as u16);
    if (field_4a8.wrapping_sub(1) as i16 as u32) != 0 {
        return this as u32;
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call2(method, (this + 0x394) as u32, platform::rel(0x8082_9FD8u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80678CC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80678cc0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80678CD0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80678cd0() {
}

/// Calls `0x80678060`.
///
/// # Original (untabled)
/// - Address: `0x80678CE0` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_80678060_80678ce0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x8067_8060usize), arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80678D40` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80678d40() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80678E80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80678e80() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80678F80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80678f80() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806790C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806790c0() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80679170` (`d_basesNP`), 144 bytes.
pub unsafe fn step_through_800dae00_80679170(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x4CC) != 0 {
            call2(0x800D_AE00, arg3.wrapping_add(0x4CC), 0);
        }
        call4(0x802D_CA98, arg3.wrapping_add(0x3F0), 0x8016_A340, 0xC, 0xF);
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
/// - Address: `0x80679950` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80679950(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806799E0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806799e0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80679AC0` (`d_basesNP`), 132 bytes.
pub unsafe fn call_slot_18_80679ac0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_93F8usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_93F8usize) + 4)));
    let field_4 = read_u32(this + 4);
    write_u32(stack, 0x4330_0000);
    let global_2 = read_f32(platform::rel(0x807C_93F0usize));
    write_u32(stack + 4, (field_4 >> 8) & 0xF);
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    write_u8(this + 0x3DC, (field_4 >> 28) as u8);
    write_f32(this + 0x3D0, (f64::from(global_2) * f64::from(fsubs(local_8, global))) as f32);
    write_u32(stack + 0xC, fctiwz((f64::from(global_2) * f64::from(fsubs(local_8, global))) as f32));
    let local_14 = read_u32(stack + 0xC);
    write_u16(this + 0x3D8, local_14 as u16);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x394) as u32, platform::rel(0x8082_A218u32), platform::rel(0x807D_0000u32), 0x4330_0000, fsubs(local_8, global), global as f32);
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80679B50` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_10_80679b50(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    1
}

/// Stores 2 fields, starting at `+0x3D4`.
///
/// # Original (untabled)
/// - Address: `0x80679B80` (`d_basesNP`), 24 bytes.
pub unsafe fn copy_into_3d4_80679b80(this: usize) {
    let global = read_f32(platform::rel(0x807C_9400usize));
    write_f32(this + 0x3D4, global);
    write_u16(this + 0x3DA, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80679BA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80679ba0() {
}

/// Stores 2 fields, starting at `+0x3D4`.
///
/// # Original (untabled)
/// - Address: `0x80679C00` (`d_basesNP`), 20 bytes.
pub unsafe fn copy_into_3d4_80679c00(this: usize) {
    let field_3d0 = read_f32(this + 0x3D0);
    write_f32(this + 0x3D4, field_3d0);
    write_u16(this + 0x3DA, 0x78);
}

/// Stores to `+0x3DD`.
///
/// # Original (untabled)
/// - Address: `0x80679C20` (`d_basesNP`), 16 bytes.
pub unsafe fn set_3dd_80679c20(this: usize) {
    let field_3dd = u32::from(read_u8(this + 0x3DD));
    write_u8(this + 0x3DD, (field_3dd ^ 1) as u8);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80679C30` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_18_80679c30(this: usize) -> u32 {
    let field_3da = u32::from(read_u16(this + 0x3DA));
    write_u16(this + 0x3DA, field_3da.wrapping_sub(1) as u16);
    if field_3da.wrapping_sub(1) & 0xFFFF != 0 {
        return this as u32;
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call2(method, (this + 0x394) as u32, platform::rel(0x8082_A218u32));
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80679CC0` (`d_basesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_80679cc0() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_BCB8usize));
    let global_2 = read_u32(platform::rel(0x807E_BCBCusize));
    let global_3 = read_u32(platform::rel(0x807E_BCC0usize));
    let global_4 = read_u32(platform::rel(0x807E_BCC4usize));
    let global_5 = read_u32(platform::rel(0x807E_BCC8usize));
    let global_6 = read_u32(platform::rel(0x807E_BCCCusize));
    let global_7 = read_u32(platform::rel(0x807E_BCD0usize));
    let global_8 = read_u32(platform::rel(0x807E_BCD4usize));
    let global_9 = read_u32(platform::rel(0x807E_BCD8usize));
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
    method_call(platform::rel(0x8082_A218u32), platform::rel(0x807E_BD00u32), platform::rel(0x807E_BCD0u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_A218usize), platform::rel(0x807E_BD50u32));
    write_u32(platform::rel(0x8082_A224usize), local_44);
    write_u32(platform::rel(0x8082_A228usize), local_48);
    write_u32(platform::rel(0x8082_A22Cusize), local_4c);
    write_u32(platform::rel(0x8082_A230usize), local_38);
    write_u32(platform::rel(0x8082_A234usize), local_3c);
    write_u32(platform::rel(0x8082_A238usize), local_40);
    write_u32(platform::rel(0x8082_A23Cusize), local_2c);
    write_u32(platform::rel(0x8082_A240usize), local_30);
    write_u32(platform::rel(0x8082_A244usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_A218u32), platform::rel(0x8067_9E80u32), platform::rel(0x8082_A208u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x807E_BCDCusize));
    let global_11 = read_u32(platform::rel(0x807E_BCE0usize));
    let global_12 = read_u32(platform::rel(0x807E_BCE4usize));
    let global_13 = read_u32(platform::rel(0x807E_BCE8usize));
    let global_14 = read_u32(platform::rel(0x807E_BCECusize));
    let global_15 = read_u32(platform::rel(0x807E_BCF0usize));
    let global_16 = read_u32(platform::rel(0x807E_BCF4usize));
    let global_17 = read_u32(platform::rel(0x807E_BCF8usize));
    let global_18 = read_u32(platform::rel(0x807E_BCFCusize));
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
    method_call(platform::rel(0x8082_A258u32), platform::rel(0x807E_BD28u32), platform::rel(0x807E_BCF4u32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_A258usize), platform::rel(0x807E_BD50u32));
    write_u32(platform::rel(0x8082_A264usize), local_20);
    write_u32(platform::rel(0x8082_A268usize), local_24);
    write_u32(platform::rel(0x8082_A26Cusize), local_28);
    write_u32(platform::rel(0x8082_A270usize), local_14);
    write_u32(platform::rel(0x8082_A274usize), local_18);
    write_u32(platform::rel(0x8082_A278usize), local_1c);
    write_u32(platform::rel(0x8082_A27Cusize), global_10);
    write_u32(platform::rel(0x8082_A280usize), local_c);
    write_u32(platform::rel(0x8082_A284usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8082_A258u32), platform::rel(0x8067_9E80u32), platform::rel(0x8082_A248u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80679EE0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80679ee0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80679F70` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80679f70(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8067A0F0` (`d_basesNP`), 232 bytes.
pub unsafe fn step_through_8067a1e0_8067a0f0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x478, (field_4 >> 4) & 3);
    call1(platform::rel(0x8067_A1E0usize), this as u32);
    let global = read_f32(platform::rel(0x807C_9454usize));
    let global_2 = read_f32(platform::rel(0x807C_9458usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(this + 0x318, global_2);
    write_f32(this + 0x31C, global_2);
    let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, f32) -> u32);
    method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x807C_943Cu32), platform::rel(0x807C_9430u32), platform::rel(0x807C_9448u32), global);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x807C_940Cu32));
    call1(0x8008_C330, (this + 0x148) as u32);
    let global_3 = read_f32(platform::rel(0x807C_945Cusize));
    let global_4 = read_f32(platform::rel(0x807C_9408usize));
    write_f32(this + 0x320, global_4);
    write_f32(this + 0x324, global_4);
    write_f32(this + 0x318, global_3);
    write_f32(this + 0x31C, global_3);
    write_f32(this + 0x328, global_3);
    write_f32(this + 0x32C, global_3);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, f32) -> u32);
    method_call((this + 0x394) as u32, platform::rel(0x8082_A298u32), global_4);
    let object_394_2 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394_2 + 0x1C) as usize;
    call1(method_2, (this + 0x394) as u32);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8067A390` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_8067a390(this: usize) -> u32 {
    let object_3f0 = read_u32(this + 0x3F0) as usize;
    let method = read_u32(object_3f0 + 0x14) as usize;
    call1(method, (this + 0x3F0) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067A3C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067a3c0() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8067A3D0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8067a3d0() -> u32 {
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8067A610` (`d_basesNP`), 156 bytes.
pub unsafe fn step_through_8067a6b0_8067a610(this: usize, arg4: usize) -> u32 {
    let object_4 = read_u32(arg4 + 4) as usize;
    let object_4_2 = read_u32(this + 4) as usize;
    let field_38c = u32::from(read_u8(object_4 + 0x38C));
    let chosen: u32;
    if field_38c == 1 {
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method = read_u32(object_60 + 0x3F4) as usize;
        call3(method, object_4 as u32, object_4_2 as u32, 0);
        let object_394 = read_u32(object_4_2 + 0x394) as usize;
        let method_2 = read_u32(object_394 + 0x18) as usize;
        let result_2 = call2(method_2, (object_4_2 + 0x394) as u32, platform::rel(0x8082_A318u32));
        chosen = result_2;
    } else {
        let chosen_2: u32;
        if field_38c != 3 {
            let field_2d = u32::from(read_u8(arg4 + 0x2D));
            let chosen_3: u32;
            if field_2d == 2 {
                let field_a1 = u32::from(read_u8(this + 0xA1));
                write_u8(this + 0xA1, (field_a1 | 2) as u8);
                let result_3 = call3(platform::rel(0x8067_A6B0usize), object_4_2 as u32, arg4 as u32, object_4 as u32);
                chosen_3 = result_3;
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

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067A7C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067a7c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067A7D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067a7d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067A8A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067a8a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067A970` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067a970() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067A980` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067a980() {
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8067A990` (`d_basesNP`), 184 bytes.
pub unsafe fn step_through_8016d4b0_8067a990(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x47C) as u32) != 0 {
            write_u32(this + 0x47C, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x47C) as u32, 0x8032_9958);
            if ((this + 0x47C) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x47C) as u32, 0);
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

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8067AA50` (`d_basesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_8067aa50() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_C028usize));
    let global_2 = read_u32(platform::rel(0x807E_C02Cusize));
    let global_3 = read_u32(platform::rel(0x807E_C030usize));
    let global_4 = read_u32(platform::rel(0x807E_C034usize));
    let global_5 = read_u32(platform::rel(0x807E_C038usize));
    let global_6 = read_u32(platform::rel(0x807E_C03Cusize));
    let global_7 = read_u32(platform::rel(0x807E_C040usize));
    let global_8 = read_u32(platform::rel(0x807E_C044usize));
    let global_9 = read_u32(platform::rel(0x807E_C048usize));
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
    method_call(platform::rel(0x8082_A298u32), platform::rel(0x807E_C094u32), platform::rel(0x807E_C040u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_A298usize), platform::rel(0x807E_C0E8u32));
    write_u32(platform::rel(0x8082_A2A4usize), local_68);
    write_u32(platform::rel(0x8082_A2A8usize), local_6c);
    write_u32(platform::rel(0x8082_A2ACusize), local_70);
    write_u32(platform::rel(0x8082_A2B0usize), local_5c);
    write_u32(platform::rel(0x8082_A2B4usize), local_60);
    write_u32(platform::rel(0x8082_A2B8usize), local_64);
    write_u32(platform::rel(0x8082_A2BCusize), local_50);
    write_u32(platform::rel(0x8082_A2C0usize), local_54);
    write_u32(platform::rel(0x8082_A2C4usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_A298u32), platform::rel(0x8067_ACD0u32), platform::rel(0x8082_A288u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x807E_C04Cusize));
    let global_11 = read_u32(platform::rel(0x807E_C050usize));
    let global_12 = read_u32(platform::rel(0x807E_C054usize));
    let global_13 = read_u32(platform::rel(0x807E_C058usize));
    let global_14 = read_u32(platform::rel(0x807E_C05Cusize));
    let global_15 = read_u32(platform::rel(0x807E_C060usize));
    let global_16 = read_u32(platform::rel(0x807E_C064usize));
    let global_17 = read_u32(platform::rel(0x807E_C068usize));
    let global_18 = read_u32(platform::rel(0x807E_C06Cusize));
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
    method_call(platform::rel(0x8082_A2D8u32), platform::rel(0x807E_C0B0u32), platform::rel(0x807E_C064u32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_A2D8usize), platform::rel(0x807E_C0E8u32));
    write_u32(platform::rel(0x8082_A2E4usize), local_44);
    write_u32(platform::rel(0x8082_A2E8usize), local_48);
    write_u32(platform::rel(0x8082_A2ECusize), local_4c);
    write_u32(platform::rel(0x8082_A2F0usize), local_38);
    write_u32(platform::rel(0x8082_A2F4usize), local_3c);
    write_u32(platform::rel(0x8082_A2F8usize), local_40);
    write_u32(platform::rel(0x8082_A2FCusize), local_2c);
    write_u32(platform::rel(0x8082_A300usize), local_30);
    write_u32(platform::rel(0x8082_A304usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_A2D8u32), platform::rel(0x8067_ACD0u32), platform::rel(0x8082_A2C8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x807E_C070usize));
    let global_20 = read_u32(platform::rel(0x807E_C074usize));
    let global_21 = read_u32(platform::rel(0x807E_C078usize));
    let global_22 = read_u32(platform::rel(0x807E_C07Cusize));
    let global_23 = read_u32(platform::rel(0x807E_C080usize));
    let global_24 = read_u32(platform::rel(0x807E_C084usize));
    let global_25 = read_u32(platform::rel(0x807E_C088usize));
    let global_26 = read_u32(platform::rel(0x807E_C08Cusize));
    let global_27 = read_u32(platform::rel(0x807E_C090usize));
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
    method_call(platform::rel(0x8082_A318u32), platform::rel(0x807E_C0CCu32), platform::rel(0x807E_C088u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_A318usize), platform::rel(0x807E_C0E8u32));
    write_u32(platform::rel(0x8082_A324usize), local_20);
    write_u32(platform::rel(0x8082_A328usize), local_24);
    write_u32(platform::rel(0x8082_A32Cusize), local_28);
    write_u32(platform::rel(0x8082_A330usize), local_14);
    write_u32(platform::rel(0x8082_A334usize), local_18);
    write_u32(platform::rel(0x8082_A338usize), local_1c);
    write_u32(platform::rel(0x8082_A33Cusize), global_19);
    write_u32(platform::rel(0x8082_A340usize), local_c);
    write_u32(platform::rel(0x8082_A344usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8082_A318u32), platform::rel(0x8067_ACD0u32), platform::rel(0x8082_A308u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8067AD30` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8067ad30(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8067ADC0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8067adc0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8067AFE0` (`d_basesNP`), 260 bytes.
pub unsafe fn step_through_8067b160_8067afe0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x8082_A398u32));
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 == 0 {
        let field_40c = read_u32(this + 0x40C);
        if field_40c != 0 {
            let object_394_2 = read_u32(this + 0x394) as usize;
            let method_3 = read_u32(object_394_2 + 0x18) as usize;
            call2(method_3, (this + 0x394) as u32, platform::rel(0x8082_A398u32));
        }
    }
    let object_394_3 = read_u32(this + 0x394) as usize;
    let method_4 = read_u32(object_394_3 + 0x10) as usize;
    call1(method_4, (this + 0x394) as u32);
    call1(platform::rel(0x8067_B160usize), this as u32);
    let object_414 = read_u32(this + 0x414) as usize;
    let method_5 = read_u32(object_414 + 0xA0) as usize;
    call6(method_5, (this + 0x414) as u32, platform::rel(0x807E_C12Cu32), 0, (this + 0xAC) as u32, 0, 0);
    let field_410 = read_u32(this + 0x410);
    if field_410 != 0 {
        call2(0x8006_4F50, this as u32, 0);
    } else {
        let result_8 = call1(platform::rel(0x8067_B1C0usize), this as u32);
        write_u32(this + 0x410, result_8);
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x8067B0F0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_10_8067b0f0(this: usize) -> u32 {
    let object_3ec = read_u32(this + 0x3EC) as usize;
    let method = read_u32(object_3ec + 0x10) as usize;
    call1(method, (this + 0x3EC) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067B120` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067b120() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8067B130` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8067b130() -> u32 {
    1
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8067B260` (`d_basesNP`), 288 bytes.
pub unsafe fn step_through_8067b380_8067b260(this: usize, arg4: usize) -> u32 {
    let object_4 = read_u32(arg4 + 4) as usize;
    let field_4 = read_u32(this + 4);
    let field_38c = u32::from(read_u8(object_4 + 0x38C));
    if field_38c == 1 {
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method = read_u32(object_60 + 0x3F0) as usize;
        let result = call1(method, object_4 as u32);
        if result == 0 {
            let object_60_2 = read_u32(object_4 + 0x60) as usize;
            let method_2 = read_u32(object_60_2 + 0x3F4) as usize;
            call3(method_2, object_4 as u32, field_4, 0);
        }
        let field_a1 = u32::from(read_u8(this + 0xA1));
        write_u8(this + 0xA1, (field_a1 | 2) as u8);
        let result_3 = call1(platform::rel(0x8067_B380usize), field_4);
        return result_3;
    }
    if field_38c == 2 {
        let object_60_3 = read_u32(object_4 + 0x60) as usize;
        let method_3 = read_u32(object_60_3 + 0x6C) as usize;
        let result_4 = call1(method_3, object_4 as u32);
        let field_2d = u32::from(read_u8(arg4 + 0x2D));
        let chosen: u32;
        if field_2d != 0xF {
            let object_60_4 = read_u32(object_4 + 0x60) as usize;
            let method_4 = read_u32(object_60_4 + 0x3F0) as usize;
            let result_5 = call1(method_4, object_4 as u32);
            if result_5 == 0 {
                let object_60_5 = read_u32(object_4 + 0x60) as usize;
                let method_5 = read_u32(object_60_5 + 0x3F4) as usize;
                call3(method_5, object_4 as u32, field_4, 0);
            }
            let field_a1_2 = u32::from(read_u8(this + 0xA1));
            write_u8(this + 0xA1, (field_a1_2 | 2) as u8);
            let result_7 = call1(platform::rel(0x8067_B380usize), field_4);
            chosen = result_7;
        } else {
            chosen = result_4;
        }
        return chosen;
    }
    this as u32
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x8067B3D0` (`d_basesNP`), 44 bytes.
pub unsafe fn copy_into_e8_8067b3d0(this: usize) -> f32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x807C_9478usize));
    let field_7f836b30 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x807C_94D0u32))) as usize);
    write_f32(this + 0xE8, field_7f836b30);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    field_7f836b30
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067B400` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067b400() {
}

/// Calls `0x8006CD40`.
///
/// # Original (untabled)
/// - Address: `0x8067B410` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_8006cd40_8067b410(arg3: u32) -> u32 {
    let result = call1(0x8006_CD40, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067B460` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067b460() {
}

/// Calls `0x80162510`.
///
/// # Original (untabled)
/// - Address: `0x8067B470` (`d_basesNP`), 24 bytes.
pub unsafe fn call_80162510_8067b470(this: usize) -> u32 {
    let field_408 = read_u32(this + 0x408);
    write_u32(this + 0x408, field_408.wrapping_sub(1));
    if (field_408.wrapping_sub(1) as i32) > 0 {
        return this as u32;
    }
    let result = call2(0x8016_2510, this as u32, field_408);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067B490` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067b490() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067B4A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067b4a0() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8067B4B0` (`d_basesNP`), 40 bytes.
pub unsafe fn call_slot_18_8067b4b0(this: usize) -> u32 {
    let field_36c = u32::from(read_u8(this + 0x36C));
    if field_36c != 2 {
        return this as u32;
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call2(method, (this + 0x394) as u32, platform::rel(0x8082_A418u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067B4E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067b4e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067B4F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067b4f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067B500` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067b500() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8067B510` (`d_basesNP`), 160 bytes.
pub unsafe fn step_through_8016d4b0_8067b510(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x414) as u32) != 0 {
            write_u32(this + 0x414, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x414) as u32, 0x8032_9958);
            if ((this + 0x414) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x414) as u32, 0);
            }
        }
        call2(0x8006_9060, (this + 0x3D0) as u32, 0xFFFF_FFFF);
        call2(0x8006_71B0, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8067B950` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8067b950(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8067B9E0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8067b9e0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067BB50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067bb50() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067BB60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067bb60() {
}

/// Stores 6 fields, starting at `+0x348`.
///
/// # Original (untabled)
/// - Address: `0x8067BBA0` (`d_basesNP`), 84 bytes.
pub unsafe fn copy_into_348_8067bba0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    let global = read_f32(0x8042_B728);
    let global_2 = read_f32(0x8042_B72C);
    let field_7f836b00 = read_f32(((field_4.rotate_left(2) & 4).wrapping_add(platform::rel(0x807C_9500u32))) as usize);
    let global_3 = read_f32(platform::rel(0x807C_9508usize));
    let global_4 = read_f32(platform::rel(0x807C_94D8usize));
    write_u8(this + 0x348, (field_4 & 1) as u8);
    write_f32(this + 0x114, global_2);
    write_f32(this + 0x118, global);
    write_f32(this + 0xE8, field_7f836b00);
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_4);
    1
}

/// Calls the virtual method in slot `+0xA0`.
///
/// # Original (untabled)
/// - Address: `0x8067BC00` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_a0_8067bc00(this: usize) -> u32 {
    let object_42c = read_u32(this + 0x42C) as usize;
    let method = read_u32(object_42c + 0xA0) as usize;
    let result = call6(method, (this + 0x42C) as u32, platform::rel(0x807E_C39Cu32), 0, (this + 0xAC) as u32, 0, 0);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8067BCB0` (`d_basesNP`), 68 bytes.
pub unsafe fn step_through_8008c3e0_8067bcb0(arg3: u32) -> u32 {
    call3(0x8008_C3E0, arg3.wrapping_add(0x148), arg3, platform::rel(0x807C_94DCu32));
    let result_2 = call1(0x8008_C330, arg3.wrapping_add(0x148));
    result_2
}

/// Runs 15 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8067BD90` (`d_basesNP`), 460 bytes.
pub unsafe fn step_through_80096300_8067bd90(this: usize, arg4: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let object_4 = read_u32(arg4 + 4) as usize;
    let object_4_2 = read_u32(this + 4) as usize;
    let field_38c = u32::from(read_u8(object_4 + 0x38C));
    let chosen: u32;
    if field_38c != 1 {
        if field_38c == 2 {
            let object_60 = read_u32(object_4 + 0x60) as usize;
            let method = read_u32(object_60 + 0x6C) as usize;
            let result = call1(method, object_4 as u32);
            let field_2d = u32::from(read_u8(arg4 + 0x2D));
            let chosen_2: u32;
            if field_2d != 0xF {
                let field_b0 = read_f32(object_4_2 + 0xB0);
                let method_call = platform::guest_fn!(0x8009_6300, fn(u32, f32) -> u32);
                let result_2 = method_call(this as u32, field_b0);
                let chosen_3: u32;
                if result_2 == 0 {
                    let object_60_2 = read_u32(object_4 + 0x60) as usize;
                    let method_2 = read_u32(object_60_2 + 0x3F0) as usize;
                    let result_3 = call1(method_2, object_4 as u32);
                    if result_3 == 0 {
                        let object_60_3 = read_u32(object_4 + 0x60) as usize;
                        let method_3 = read_u32(object_60_3 + 0x3F4) as usize;
                        call3(method_3, object_4 as u32, object_4_2 as u32, 0);
                    }
                    let object_60_4 = read_u32(object_4 + 0x60) as usize;
                    let method_4 = read_u32(object_60_4 + 0x3D4) as usize;
                    let result_5 = call1(method_4, object_4 as u32);
                    if result_5 != 0 {
                        let global = read_u32(0x8042_9D60);
                        call2(0x8006_A4B0, stack as u32, (object_4_2 + 0xAC) as u32);
                        call4(0x8019_8C30, global, 0x268, stack as u32, 0);
                    }
                    let field_a1 = u32::from(read_u8(this + 0xA1));
                    write_u8(this + 0xA1, (field_a1 | 2) as u8);
                    let result_8 = call1(0x8004_0EC0, object_4_2 as u32);
                    chosen_3 = result_8;
                } else {
                    chosen_3 = result_2;
                }
                chosen_2 = chosen_3;
            } else {
                chosen_2 = result;
            }
            return chosen_2;
        }
        chosen = this as u32;
    } else {
        let field_b0_2 = read_f32(object_4_2 + 0xB0);
        let method_call = platform::guest_fn!(0x8009_6300, fn(u32, f32) -> u32);
        let result_9 = method_call(this as u32, field_b0_2);
        if result_9 == 0 {
            let object_60_5 = read_u32(object_4 + 0x60) as usize;
            let method_5 = read_u32(object_60_5 + 0x3F0) as usize;
            let result_10 = call1(method_5, object_4 as u32);
            if result_10 == 0 {
                let object_60_6 = read_u32(object_4 + 0x60) as usize;
                let method_6 = read_u32(object_60_6 + 0x3F4) as usize;
                call3(method_6, object_4 as u32, object_4_2 as u32, 0);
            }
            let object_60_7 = read_u32(object_4 + 0x60) as usize;
            let method_7 = read_u32(object_60_7 + 0x3D4) as usize;
            let result_12 = call1(method_7, object_4 as u32);
            if result_12 != 0 {
                let global_2 = read_u32(0x8042_9D60);
                call2(0x8006_A4B0, (stack + 8) as u32, (object_4_2 + 0xAC) as u32);
                call4(0x8019_8C30, global_2, 0x268, (stack + 8) as u32, 0);
            }
            let field_a1_2 = u32::from(read_u8(this + 0xA1));
            write_u8(this + 0xA1, (field_a1_2 | 2) as u8);
            let result_15 = call1(0x8004_0EC0, object_4_2 as u32);
            return result_15;
        }
        chosen = result_9;
    }
    chosen
}

/// Calls `0x80040DD0`.
///
/// # Original (untabled)
/// - Address: `0x8067BF60` (`d_basesNP`), 32 bytes.
pub unsafe fn call_80040dd0_8067bf60(arg3: u32) -> u32 {
    let global = read_u32(platform::rel(0x8082_A448usize));
    write_u32(platform::rel(0x8082_A448usize), global.wrapping_sub(1));
    if (global.wrapping_sub(1) as i32) < 0 {
        write_u32(platform::rel(0x8082_A448usize), 0);
    }
    let result = call2(0x8004_0DD0, arg3, global);
    result
}

/// Calls `0x800412B0`.
///
/// # Original (untabled)
/// - Address: `0x8067BF80` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_800412b0_8067bf80(arg3: u32) -> u32 {
    let result = call1(0x8004_12B0, arg3);
    result
}

/// Calls `0x800412C0`.
///
/// # Original (untabled)
/// - Address: `0x8067BF90` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_800412c0_8067bf90(arg3: u32) -> u32 {
    let result = call1(0x8004_12C0, arg3);
    result
}

/// Calls `0x80040EC0`.
///
/// # Original (untabled)
/// - Address: `0x8067C0D0` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_80040ec0_8067c0d0(arg3: u32) -> u32 {
    let result = call1(0x8004_0EC0, arg3);
    result
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8067C0E0` (`d_basesNP`), 12 bytes.
pub unsafe fn get_0_8067c0e0() -> f32 {
    let global = read_f32(platform::rel(0x807C_9568usize));
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067C0F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067c0f0() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8067C100` (`d_basesNP`), 164 bytes.
pub unsafe fn step_through_8016d4b0_8067c100(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if (this as u32) != 0 {
            if ((this + 0x42C) as u32) != 0 {
                write_u32(this + 0x42C, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x42C) as u32, 0x8032_9958);
                if ((this + 0x42C) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x42C) as u32, 0);
                }
            }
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
/// - Address: `0x8067C1B0` (`d_basesNP`), 292 bytes.
pub unsafe fn step_through_8067c3a0_8067c1b0() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_C504usize));
    let global_2 = read_u32(platform::rel(0x807E_C508usize));
    let global_3 = read_u32(platform::rel(0x807E_C50Cusize));
    let global_4 = read_u32(platform::rel(0x807E_C510usize));
    let global_5 = read_u32(platform::rel(0x807E_C514usize));
    let global_6 = read_u32(platform::rel(0x807E_C518usize));
    let global_7 = read_u32(platform::rel(0x807E_C51Cusize));
    let global_8 = read_u32(platform::rel(0x807E_C520usize));
    let global_9 = read_u32(platform::rel(0x807E_C524usize));
    write_u32(stack, global);
    write_u32(stack + 4, global_2);
    write_u32(stack + 8, global_3);
    write_u32(stack + 0xC, global_4);
    write_u32(stack + 0x10, global_5);
    write_u32(stack + 0x14, global_6);
    write_u32(stack + 0x18, global_7);
    write_u32(stack + 0x1C, global_8);
    write_u32(stack + 0x20, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x8067_C3A0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x807E_C51Cu32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x8082_A458u32), platform::rel(0x807E_C528u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_A464usize), local_20);
    write_u32(platform::rel(0x8082_A468usize), local_24);
    write_u32(platform::rel(0x8082_A46Cusize), local_28);
    write_u32(platform::rel(0x8082_A470usize), local_14);
    write_u32(platform::rel(0x8082_A474usize), local_18);
    write_u32(platform::rel(0x8082_A478usize), local_1c);
    write_u32(platform::rel(0x8082_A47Cusize), local_8);
    write_u32(platform::rel(0x8082_A480usize), local_c);
    write_u32(platform::rel(0x8082_A484usize), local_10);
    write_u32(platform::rel(0x8082_A458usize), platform::rel(0x807E_C548u32));
    write_u32(platform::rel(0x8082_A488usize), result);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_3 = method_call(platform::rel(0x8082_A458u32), platform::rel(0x8067_C340u32), platform::rel(0x8082_A44Cu32), platform::rel(0x807E_C548u32), local_c, local_8, local_1c, local_18);
    result_3
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x8067C2E0` (`d_basesNP`), 88 bytes.
pub unsafe fn destroy_8067c2e0(arg3: u32, arg4: u32) {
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
/// - Address: `0x8067C3B0` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_8067c490_8067c3b0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x8067_C490usize), field_30);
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
/// - Address: `0x8067C600` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8067c600(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067C770` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067c770() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067C780` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067c780() {
}

/// Stores 2 fields, starting at `+0x554`.
///
/// # Original (untabled)
/// - Address: `0x8067CA10` (`d_basesNP`), 40 bytes.
pub unsafe fn copy_into_554_8067ca10(this: usize) {
    let field_554 = read_u32(this + 0x554);
    if (field_554 as i32) <= 0 {
        return;
    }
    write_u32(this + 0x554, field_554.wrapping_sub(1));
    if field_554.wrapping_sub(1) != 0 {
        return;
    }
    let global = read_f32(platform::rel(0x807C_95CCusize));
    write_f32(this + 0xB4, global);
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8067CA40` (`d_basesNP`), 96 bytes.
pub unsafe fn step_through_8008c3e0_8067ca40(this: usize) {
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x807C_95A4u32));
    call1(0x8008_C330, (this + 0x148) as u32);
    let field_4 = read_u32(this + 4);
    if (field_4 >> 20) & 1 != 0 {
        let global = read_f32(platform::rel(0x807C_95D0usize));
        write_f32(this + 0x16C, global);
        write_f32(this + 0x170, global);
    }
}

/// Runs 15 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8067CB10` (`d_basesNP`), 472 bytes.
pub unsafe fn step_through_80096300_8067cb10(this: usize, arg4: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let object_4 = read_u32(arg4 + 4) as usize;
    let object_4_2 = read_u32(this + 4) as usize;
    let field_38c = u32::from(read_u8(object_4 + 0x38C));
    let chosen: u32;
    if field_38c != 1 {
        if field_38c == 2 {
            let object_60 = read_u32(object_4 + 0x60) as usize;
            let method = read_u32(object_60 + 0x6C) as usize;
            let result = call1(method, object_4 as u32);
            let field_0 = u32::from(read_u8(result as usize));
            let chosen_2: u32;
            if field_0 < 4 {
                let field_2d = u32::from(read_u8(arg4 + 0x2D));
                let chosen_3: u32;
                if field_2d != 0xF {
                    let field_b0 = read_f32(object_4_2 + 0xB0);
                    let method_call = platform::guest_fn!(0x8009_6300, fn(u32, f32) -> u32);
                    let result_2 = method_call(this as u32, field_b0);
                    let chosen_4: u32;
                    if result_2 == 0 {
                        let object_60_2 = read_u32(object_4 + 0x60) as usize;
                        let method_2 = read_u32(object_60_2 + 0x3F0) as usize;
                        let result_3 = call1(method_2, object_4 as u32);
                        if result_3 == 0 {
                            let object_60_3 = read_u32(object_4 + 0x60) as usize;
                            let method_3 = read_u32(object_60_3 + 0x3F4) as usize;
                            call3(method_3, object_4 as u32, object_4_2 as u32, 0);
                        }
                        let object_60_4 = read_u32(object_4 + 0x60) as usize;
                        let method_4 = read_u32(object_60_4 + 0x3D4) as usize;
                        let result_5 = call1(method_4, object_4 as u32);
                        if result_5 != 0 {
                            let global = read_u32(0x8042_9D60);
                            call2(0x8006_A4B0, stack as u32, (object_4_2 + 0xAC) as u32);
                            call4(0x8019_8C30, global, 0x268, stack as u32, 0);
                        }
                        let field_a1 = u32::from(read_u8(this + 0xA1));
                        write_u8(this + 0xA1, (field_a1 | 2) as u8);
                        let result_8 = call1(0x8004_0EC0, object_4_2 as u32);
                        chosen_4 = result_8;
                    } else {
                        chosen_4 = result_2;
                    }
                    chosen_3 = chosen_4;
                } else {
                    chosen_3 = result;
                }
                chosen_2 = chosen_3;
            } else {
                chosen_2 = result;
            }
            return chosen_2;
        }
        chosen = this as u32;
    } else {
        let field_b0_2 = read_f32(object_4_2 + 0xB0);
        let method_call = platform::guest_fn!(0x8009_6300, fn(u32, f32) -> u32);
        let result_9 = method_call(this as u32, field_b0_2);
        if result_9 == 0 {
            let object_60_5 = read_u32(object_4 + 0x60) as usize;
            let method_5 = read_u32(object_60_5 + 0x3F0) as usize;
            let result_10 = call1(method_5, object_4 as u32);
            if result_10 == 0 {
                let object_60_6 = read_u32(object_4 + 0x60) as usize;
                let method_6 = read_u32(object_60_6 + 0x3F4) as usize;
                call3(method_6, object_4 as u32, object_4_2 as u32, 0);
            }
            let object_60_7 = read_u32(object_4 + 0x60) as usize;
            let method_7 = read_u32(object_60_7 + 0x3D4) as usize;
            let result_12 = call1(method_7, object_4 as u32);
            if result_12 != 0 {
                let global_2 = read_u32(0x8042_9D60);
                call2(0x8006_A4B0, (stack + 8) as u32, (object_4_2 + 0xAC) as u32);
                call4(0x8019_8C30, global_2, 0x268, (stack + 8) as u32, 0);
            }
            let field_a1_2 = u32::from(read_u8(this + 0xA1));
            write_u8(this + 0xA1, (field_a1_2 | 2) as u8);
            let result_15 = call1(0x8004_0EC0, object_4_2 as u32);
            return result_15;
        }
        chosen = result_9;
    }
    chosen
}

/// Calls `0x80040DD0`.
///
/// # Original (untabled)
/// - Address: `0x8067CCF0` (`d_basesNP`), 32 bytes.
pub unsafe fn call_80040dd0_8067ccf0(arg3: u32) -> u32 {
    let global = read_u32(platform::rel(0x8082_A490usize));
    write_u32(platform::rel(0x8082_A490usize), global.wrapping_sub(1));
    if (global.wrapping_sub(1) as i32) < 0 {
        write_u32(platform::rel(0x8082_A490usize), 0);
    }
    let result = call2(0x8004_0DD0, arg3, global);
    result
}

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x8067CDF0` (`d_basesNP`), 36 bytes.
pub unsafe fn test_state_8067cdf0(this: usize) -> f32 {
    let field_4 = read_u32(this + 4);
    if (field_4 >> 20) & 1 != 0 {
        let global = read_f32(platform::rel(0x807C_95E0usize));
        return global;
    }
    let global_2 = read_f32(platform::rel(0x807C_95E4usize));
    global_2
}

/// Calls `0x800412B0`.
///
/// # Original (untabled)
/// - Address: `0x8067CE20` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_800412b0_8067ce20(arg3: u32) -> u32 {
    let result = call1(0x8004_12B0, arg3);
    result
}

/// Calls `0x800412C0`.
///
/// # Original (untabled)
/// - Address: `0x8067CE30` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_800412c0_8067ce30(arg3: u32) -> u32 {
    let result = call1(0x8004_12C0, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8067CE40` (`d_basesNP`), 124 bytes.
pub unsafe fn step_through_8006cd40_8067ce40(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x8006_CD40, arg3);
    call1(platform::rel(0x8067_CD10usize), arg3);
    let result_3 = call1(platform::rel(0x8067_CD60usize), arg3);
    let chosen: u32;
    if result_3 != 0 {
        let global = read_u32(0x8042_9D60);
        call2(0x8006_A4B0, stack as u32, arg3.wrapping_add(0xAC));
        call4(0x8019_8C30, global, 0x268, stack as u32, 0);
        let result_6 = call1(0x8004_0EC0, arg3);
        chosen = result_6;
    } else {
        chosen = result_3;
    }
    chosen
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8067CEC0` (`d_basesNP`), 164 bytes.
pub unsafe fn step_through_8016d4b0_8067cec0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if (this as u32) != 0 {
            if ((this + 0x42C) as u32) != 0 {
                write_u32(this + 0x42C, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x42C) as u32, 0x8032_9958);
                if ((this + 0x42C) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x42C) as u32, 0);
                }
            }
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
/// - Address: `0x8067CF70` (`d_basesNP`), 464 bytes.
pub unsafe fn step_through_8067d200_8067cf70() -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_C724usize));
    let global_2 = read_f32(platform::rel(0x807C_95E8usize));
    let global_3 = read_f32(platform::rel(0x807C_95F0usize));
    let global_4 = read_f32(platform::rel(0x807C_95ECusize));
    let global_5 = read_f32(platform::rel(0x807C_95F4usize));
    let global_6 = read_f32(platform::rel(0x807C_95F8usize));
    let global_7 = read_f32(platform::rel(0x807C_95FCusize));
    let global_8 = read_f32(platform::rel(0x807C_9600usize));
    let global_9 = read_f32(platform::rel(0x807C_9604usize));
    let global_10 = read_f32(platform::rel(0x807C_9608usize));
    let global_11 = read_u32(platform::rel(0x807E_C728usize));
    let global_12 = read_u32(platform::rel(0x807E_C72Cusize));
    let global_13 = read_u32(platform::rel(0x807E_C730usize));
    let global_14 = read_u32(platform::rel(0x807E_C734usize));
    let global_15 = read_u32(platform::rel(0x807E_C738usize));
    let global_16 = read_u32(platform::rel(0x807E_C73Cusize));
    let global_17 = read_u32(platform::rel(0x807E_C740usize));
    let global_18 = read_u32(platform::rel(0x807E_C744usize));
    write_f32(platform::rel(0x8082_A498usize), global_2);
    write_f32(platform::rel(0x8082_A49Cusize), global_4);
    write_f32(platform::rel(0x8082_A4A0usize), global_2);
    write_f32(platform::rel(0x8082_A4A4usize), global_2);
    write_f32(platform::rel(0x8082_A4A8usize), global_3);
    write_f32(platform::rel(0x8082_A4ACusize), global_5);
    write_f32(platform::rel(0x8082_A4B0usize), global_3);
    write_f32(platform::rel(0x8082_A4B4usize), global_6);
    write_f32(platform::rel(0x8082_A4B8usize), global_2);
    write_f32(platform::rel(0x8082_A4BCusize), global_2);
    write_f32(platform::rel(0x8082_A4C0usize), global_2);
    write_f32(platform::rel(0x8082_A4C4usize), global_4);
    write_f32(platform::rel(0x8082_A4C8usize), global_3);
    write_f32(platform::rel(0x8082_A4CCusize), global_6);
    write_f32(platform::rel(0x8082_A4D0usize), global_3);
    write_f32(platform::rel(0x8082_A4D4usize), global_5);
    write_f32(platform::rel(0x8082_A4D8usize), global_4);
    write_f32(platform::rel(0x8082_A4DCusize), global_2);
    write_f32(platform::rel(0x8082_A4E0usize), global_7);
    write_f32(platform::rel(0x8082_A4E4usize), global_2);
    write_f32(platform::rel(0x8082_A4E8usize), global_5);
    write_f32(platform::rel(0x8082_A4ECusize), global_3);
    write_f32(platform::rel(0x8082_A4F0usize), global_8);
    write_f32(platform::rel(0x8082_A4F4usize), global_3);
    write_f32(platform::rel(0x8082_A4F8usize), global_2);
    write_f32(platform::rel(0x8082_A4FCusize), global_2);
    write_f32(platform::rel(0x8082_A500usize), global_9);
    write_f32(platform::rel(0x8082_A504usize), global_2);
    write_f32(platform::rel(0x8082_A508usize), global_6);
    write_f32(platform::rel(0x8082_A50Cusize), global_3);
    write_f32(platform::rel(0x8082_A510usize), global_10);
    write_f32(platform::rel(0x8082_A514usize), global_3);
    write_u32(stack, global);
    write_u32(stack + 4, global_11);
    write_u32(stack + 8, global_12);
    write_u32(stack + 0xC, global_13);
    write_u32(stack + 0x10, global_14);
    write_u32(stack + 0x14, global_15);
    write_u32(stack + 0x18, global_16);
    write_u32(stack + 0x1C, global_17);
    write_u32(stack + 0x20, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x8067_D200usize), fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call(platform::rel(0x807E_C73Cu32), global_17, global_16, global_15, global_14, global_13, global_12, global_11, global_9, global_8, global_7, global_6, global_5, global_3, global_4, global_2);
    call2(0x8015_F7C0, platform::rel(0x8082_A524u32), platform::rel(0x807E_C748u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_A530usize), local_20);
    write_u32(platform::rel(0x8082_A534usize), local_24);
    write_u32(platform::rel(0x8082_A538usize), local_28);
    write_u32(platform::rel(0x8082_A53Cusize), local_14);
    write_u32(platform::rel(0x8082_A540usize), local_18);
    write_u32(platform::rel(0x8082_A544usize), local_1c);
    write_u32(platform::rel(0x8082_A548usize), local_8);
    write_u32(platform::rel(0x8082_A54Cusize), local_c);
    write_u32(platform::rel(0x8082_A550usize), local_10);
    write_u32(platform::rel(0x8082_A524usize), platform::rel(0x807E_C76Cu32));
    write_u32(platform::rel(0x8082_A554usize), result);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_3 = method_call(platform::rel(0x8082_A524u32), platform::rel(0x8067_D1A0u32), platform::rel(0x8082_A518u32), platform::rel(0x807E_C76Cu32), local_c, local_8, local_1c, local_18);
    result_3
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8067D210` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_8067d2f0_8067d210(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x8067_D2F0usize), field_30);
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
/// - Address: `0x8067D460` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8067d460(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8067D540` (`d_basesNP`), 76 bytes.
pub unsafe fn create_8067d540() -> u32 {
    let result = call1(0x8016_28C0, 0x3F8);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_C830u32));
    }
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8067D590` (`d_basesNP`), 76 bytes.
pub unsafe fn create_8067d590() -> u32 {
    let result = call1(0x8016_28C0, 0x3F8);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_C830u32));
    }
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8067D5E0` (`d_basesNP`), 76 bytes.
pub unsafe fn create_8067d5e0() -> u32 {
    let result = call1(0x8016_28C0, 0x3F8);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_C830u32));
    }
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8067D630` (`d_basesNP`), 76 bytes.
pub unsafe fn create_8067d630() -> u32 {
    let result = call1(0x8016_28C0, 0x3F8);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_C830u32));
    }
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8067D680` (`d_basesNP`), 76 bytes.
pub unsafe fn create_8067d680() -> u32 {
    let result = call1(0x8016_28C0, 0x3F8);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_C830u32));
    }
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8067D6D0` (`d_basesNP`), 76 bytes.
pub unsafe fn create_8067d6d0() -> u32 {
    let result = call1(0x8016_28C0, 0x3F8);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_C830u32));
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8067DC00` (`d_basesNP`), 72 bytes.
pub unsafe fn step_through_8067ecc0_8067dc00(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x8067_ECC0usize), this as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067DDF0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067ddf0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067DE00` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067de00() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067DE10` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067de10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067DE20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067de20() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067DE30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067de30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067DFB0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067dfb0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067DFC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067dfc0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067E140` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067e140() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067E150` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067e150() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067E300` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067e300() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067E310` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067e310() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067E620` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067e620() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067E630` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067e630() {
}

/// Writes fixed values, starting at `+0x3EA`.
///
/// # Original (untabled)
/// - Address: `0x8067EAD0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_3ea_8067ead0(this: usize) {
    write_u8(this + 0x3EA, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8067EAE0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8067eae0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8067ED80` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800671b0_8067ed80(arg3: u32, arg4: u32) {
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
/// - Address: `0x8067EDE0` (`d_basesNP`), 1388 bytes.
pub unsafe fn step_through_8015f7c0_8067ede0() -> u32 {
    // The original's frame of 0x120 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 70]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_C910usize));
    let global_2 = read_u32(platform::rel(0x807E_C914usize));
    let global_3 = read_u32(platform::rel(0x807E_C918usize));
    let global_4 = read_u32(platform::rel(0x807E_C91Cusize));
    let global_5 = read_u32(platform::rel(0x807E_C920usize));
    let global_6 = read_u32(platform::rel(0x807E_C924usize));
    let global_7 = read_u32(platform::rel(0x807E_C928usize));
    let global_8 = read_u32(platform::rel(0x807E_C92Cusize));
    let global_9 = read_u32(platform::rel(0x807E_C930usize));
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
    method_call(platform::rel(0x8082_A568u32), platform::rel(0x807E_CA0Cu32), platform::rel(0x807E_C928u32), global_8, global_7, global_6, global_5, global_4);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x8082_A568usize), platform::rel(0x807E_CB04u32));
    write_u32(platform::rel(0x8082_A574usize), local_f8);
    write_u32(platform::rel(0x8082_A578usize), local_fc);
    write_u32(platform::rel(0x8082_A57Cusize), local_100);
    write_u32(platform::rel(0x8082_A580usize), local_ec);
    write_u32(platform::rel(0x8082_A584usize), local_f0);
    write_u32(platform::rel(0x8082_A588usize), local_f4);
    write_u32(platform::rel(0x8082_A58Cusize), local_e0);
    write_u32(platform::rel(0x8082_A590usize), local_e4);
    write_u32(platform::rel(0x8082_A594usize), local_e8);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_A568u32), platform::rel(0x8067_F350u32), platform::rel(0x8082_A558u32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_10 = read_u32(platform::rel(0x807E_C934usize));
    let global_11 = read_u32(platform::rel(0x807E_C938usize));
    let global_12 = read_u32(platform::rel(0x807E_C93Cusize));
    let global_13 = read_u32(platform::rel(0x807E_C940usize));
    let global_14 = read_u32(platform::rel(0x807E_C944usize));
    let global_15 = read_u32(platform::rel(0x807E_C948usize));
    let global_16 = read_u32(platform::rel(0x807E_C94Cusize));
    let global_17 = read_u32(platform::rel(0x807E_C950usize));
    let global_18 = read_u32(platform::rel(0x807E_C954usize));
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
    method_call(platform::rel(0x8082_A5A8u32), platform::rel(0x807E_CA2Cu32), platform::rel(0x807E_C94Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x8082_A5A8usize), platform::rel(0x807E_CB04u32));
    write_u32(platform::rel(0x8082_A5B4usize), local_d4);
    write_u32(platform::rel(0x8082_A5B8usize), local_d8);
    write_u32(platform::rel(0x8082_A5BCusize), local_dc);
    write_u32(platform::rel(0x8082_A5C0usize), local_c8);
    write_u32(platform::rel(0x8082_A5C4usize), local_cc);
    write_u32(platform::rel(0x8082_A5C8usize), local_d0);
    write_u32(platform::rel(0x8082_A5CCusize), local_bc);
    write_u32(platform::rel(0x8082_A5D0usize), local_c0);
    write_u32(platform::rel(0x8082_A5D4usize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_A5A8u32), platform::rel(0x8067_F350u32), platform::rel(0x8082_A598u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_19 = read_u32(platform::rel(0x807E_C958usize));
    let global_20 = read_u32(platform::rel(0x807E_C95Cusize));
    let global_21 = read_u32(platform::rel(0x807E_C960usize));
    let global_22 = read_u32(platform::rel(0x807E_C964usize));
    let global_23 = read_u32(platform::rel(0x807E_C968usize));
    let global_24 = read_u32(platform::rel(0x807E_C96Cusize));
    let global_25 = read_u32(platform::rel(0x807E_C970usize));
    let global_26 = read_u32(platform::rel(0x807E_C974usize));
    let global_27 = read_u32(platform::rel(0x807E_C978usize));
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
    method_call(platform::rel(0x8082_A5E8u32), platform::rel(0x807E_CA50u32), platform::rel(0x807E_C970u32), global_26, global_25, global_24, global_23, global_22);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x8082_A5E8usize), platform::rel(0x807E_CB04u32));
    write_u32(platform::rel(0x8082_A5F4usize), local_b0);
    write_u32(platform::rel(0x8082_A5F8usize), local_b4);
    write_u32(platform::rel(0x8082_A5FCusize), local_b8);
    write_u32(platform::rel(0x8082_A600usize), local_a4);
    write_u32(platform::rel(0x8082_A604usize), local_a8);
    write_u32(platform::rel(0x8082_A608usize), local_ac);
    write_u32(platform::rel(0x8082_A60Cusize), local_98);
    write_u32(platform::rel(0x8082_A610usize), local_9c);
    write_u32(platform::rel(0x8082_A614usize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_A5E8u32), platform::rel(0x8067_F350u32), platform::rel(0x8082_A5D8u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_28 = read_u32(platform::rel(0x807E_C97Cusize));
    let global_29 = read_u32(platform::rel(0x807E_C980usize));
    let global_30 = read_u32(platform::rel(0x807E_C984usize));
    let global_31 = read_u32(platform::rel(0x807E_C988usize));
    let global_32 = read_u32(platform::rel(0x807E_C98Cusize));
    let global_33 = read_u32(platform::rel(0x807E_C990usize));
    let global_34 = read_u32(platform::rel(0x807E_C994usize));
    let global_35 = read_u32(platform::rel(0x807E_C998usize));
    let global_36 = read_u32(platform::rel(0x807E_C99Cusize));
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
    method_call(platform::rel(0x8082_A628u32), platform::rel(0x807E_CA74u32), platform::rel(0x807E_C994u32), global_35, global_34, global_33, global_32, global_31);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_A628usize), platform::rel(0x807E_CB04u32));
    write_u32(platform::rel(0x8082_A634usize), local_8c);
    write_u32(platform::rel(0x8082_A638usize), local_90);
    write_u32(platform::rel(0x8082_A63Cusize), local_94);
    write_u32(platform::rel(0x8082_A640usize), local_80);
    write_u32(platform::rel(0x8082_A644usize), local_84);
    write_u32(platform::rel(0x8082_A648usize), local_88);
    write_u32(platform::rel(0x8082_A64Cusize), local_74);
    write_u32(platform::rel(0x8082_A650usize), local_78);
    write_u32(platform::rel(0x8082_A654usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_A628u32), platform::rel(0x8067_F350u32), platform::rel(0x8082_A618u32), local_78, local_74, local_88, local_84, local_80);
    let global_37 = read_u32(platform::rel(0x807E_C9A0usize));
    let global_38 = read_u32(platform::rel(0x807E_C9A4usize));
    let global_39 = read_u32(platform::rel(0x807E_C9A8usize));
    let global_40 = read_u32(platform::rel(0x807E_C9ACusize));
    let global_41 = read_u32(platform::rel(0x807E_C9B0usize));
    let global_42 = read_u32(platform::rel(0x807E_C9B4usize));
    let global_43 = read_u32(platform::rel(0x807E_C9B8usize));
    let global_44 = read_u32(platform::rel(0x807E_C9BCusize));
    let global_45 = read_u32(platform::rel(0x807E_C9C0usize));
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
    method_call(platform::rel(0x8082_A668u32), platform::rel(0x807E_CA98u32), platform::rel(0x807E_C9B8u32), global_44, global_43, global_42, global_41, global_40);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_A668usize), platform::rel(0x807E_CB04u32));
    write_u32(platform::rel(0x8082_A674usize), local_68);
    write_u32(platform::rel(0x8082_A678usize), local_6c);
    write_u32(platform::rel(0x8082_A67Cusize), local_70);
    write_u32(platform::rel(0x8082_A680usize), local_5c);
    write_u32(platform::rel(0x8082_A684usize), local_60);
    write_u32(platform::rel(0x8082_A688usize), local_64);
    write_u32(platform::rel(0x8082_A68Cusize), local_50);
    write_u32(platform::rel(0x8082_A690usize), local_54);
    write_u32(platform::rel(0x8082_A694usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_A668u32), platform::rel(0x8067_F350u32), platform::rel(0x8082_A658u32), local_54, local_50, local_64, local_60, local_5c);
    let global_46 = read_u32(platform::rel(0x807E_C9C4usize));
    let global_47 = read_u32(platform::rel(0x807E_C9C8usize));
    let global_48 = read_u32(platform::rel(0x807E_C9CCusize));
    let global_49 = read_u32(platform::rel(0x807E_C9D0usize));
    let global_50 = read_u32(platform::rel(0x807E_C9D4usize));
    let global_51 = read_u32(platform::rel(0x807E_C9D8usize));
    let global_52 = read_u32(platform::rel(0x807E_C9DCusize));
    let global_53 = read_u32(platform::rel(0x807E_C9E0usize));
    let global_54 = read_u32(platform::rel(0x807E_C9E4usize));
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
    method_call(platform::rel(0x8082_A6A8u32), platform::rel(0x807E_CABCu32), platform::rel(0x807E_C9DCu32), global_53, global_52, global_51, global_50, global_49);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_A6A8usize), platform::rel(0x807E_CB04u32));
    write_u32(platform::rel(0x8082_A6B4usize), local_44);
    write_u32(platform::rel(0x8082_A6B8usize), local_48);
    write_u32(platform::rel(0x8082_A6BCusize), local_4c);
    write_u32(platform::rel(0x8082_A6C0usize), local_38);
    write_u32(platform::rel(0x8082_A6C4usize), local_3c);
    write_u32(platform::rel(0x8082_A6C8usize), local_40);
    write_u32(platform::rel(0x8082_A6CCusize), local_2c);
    write_u32(platform::rel(0x8082_A6D0usize), local_30);
    write_u32(platform::rel(0x8082_A6D4usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_A6A8u32), platform::rel(0x8067_F350u32), platform::rel(0x8082_A698u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_55 = read_u32(platform::rel(0x807E_C9E8usize));
    let global_56 = read_u32(platform::rel(0x807E_C9ECusize));
    let global_57 = read_u32(platform::rel(0x807E_C9F0usize));
    let global_58 = read_u32(platform::rel(0x807E_C9F4usize));
    let global_59 = read_u32(platform::rel(0x807E_C9F8usize));
    let global_60 = read_u32(platform::rel(0x807E_C9FCusize));
    let global_61 = read_u32(platform::rel(0x807E_CA00usize));
    let global_62 = read_u32(platform::rel(0x807E_CA04usize));
    let global_63 = read_u32(platform::rel(0x807E_CA08usize));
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
    method_call(platform::rel(0x8082_A6E8u32), platform::rel(0x807E_CAE0u32), platform::rel(0x807E_CA00u32), global_62, global_61, global_60, global_59, global_58);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_A6E8usize), platform::rel(0x807E_CB04u32));
    write_u32(platform::rel(0x8082_A6F4usize), local_20);
    write_u32(platform::rel(0x8082_A6F8usize), local_24);
    write_u32(platform::rel(0x8082_A6FCusize), local_28);
    write_u32(platform::rel(0x8082_A700usize), local_14);
    write_u32(platform::rel(0x8082_A704usize), local_18);
    write_u32(platform::rel(0x8082_A708usize), local_1c);
    write_u32(platform::rel(0x8082_A70Cusize), global_55);
    write_u32(platform::rel(0x8082_A710usize), local_c);
    write_u32(platform::rel(0x8082_A714usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_14 = method_call(platform::rel(0x8082_A6E8u32), platform::rel(0x8067_F350u32), platform::rel(0x8082_A6D8u32), local_c, global_55, local_1c, local_18, local_14);
    result_14
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8067F3B0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8067f3b0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8067F440` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8067f440(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80680310` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_80064f50_80680310(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    write_u8(this + 0x374D, 0xFF);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80680FB0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80680fb0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80680FC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80680fc0() {
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80681280` (`d_basesNP`), 228 bytes.
pub unsafe fn step_through_802dca98_80681280(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x2194), 0x8007_F810, 0xE4, 0x18);
        call4(0x802D_CA98, arg3.wrapping_add(0xC34), 0x8007_F810, 0xE4, 0x18);
        call4(0x802D_CA98, arg3.wrapping_add(0x7F4), platform::rel(0x8067_F610u32), 0x88, 8);
        call2(0x8016_9D20, arg3.wrapping_add(0x7B4), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x790), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x774), 0xFFFF_FFFF);
        call4(0x802D_CA98, arg3.wrapping_add(0x3D4), platform::rel(0x8065_0B00u32), 0x74, 8);
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80681370` (`d_basesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_80681370() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_CDB8usize));
    let global_2 = read_u32(platform::rel(0x807E_CDC4usize));
    let global_3 = read_u32(platform::rel(0x807E_CDBCusize));
    let global_4 = read_u32(platform::rel(0x807E_CDC0usize));
    let global_5 = read_u32(platform::rel(0x807E_CDC8usize));
    let global_6 = read_u32(platform::rel(0x807E_CDCCusize));
    let global_7 = read_u32(platform::rel(0x807E_CDD0usize));
    let global_8 = read_u32(platform::rel(0x807E_CDD4usize));
    let global_9 = read_u32(platform::rel(0x807E_CDD8usize));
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
    method_call(platform::rel(0x8082_A728u32), platform::rel(0x807E_CDDCu32), platform::rel(0x807E_CDD0u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_A728usize), platform::rel(0x807E_CE00u32));
    write_u32(platform::rel(0x8082_A734usize), local_20);
    write_u32(platform::rel(0x8082_A738usize), local_24);
    write_u32(platform::rel(0x8082_A73Cusize), local_28);
    write_u32(platform::rel(0x8082_A740usize), local_14);
    write_u32(platform::rel(0x8082_A744usize), local_18);
    write_u32(platform::rel(0x8082_A748usize), local_1c);
    write_u32(platform::rel(0x8082_A74Cusize), local_8);
    write_u32(platform::rel(0x8082_A750usize), local_c);
    write_u32(platform::rel(0x8082_A754usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x8082_A728u32), platform::rel(0x8068_1480u32), platform::rel(0x8082_A718u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806814E0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806814e0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80681570` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80681570(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80681670` (`d_basesNP`), 556 bytes.
pub unsafe fn step_through_80681b90_80681670(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4 = read_u32(this + 4);
    write_u8(this + 0x348, (field_4 & 1) as u8);
    write_u32(this + 0x4C4, (field_4 >> 20) & 0xF);
    write_u8(this + 0x4F4, (field_4 >> 24) as u8);
    let chosen: f32;
    if (field_4 >> 20) & 0xF != 0 {
        let global = read_f32(platform::rel(0x807C_96E4usize));
        let field_7f83693c = read_f32(((((field_4 >> 20) & 0xF) << 2).wrapping_add(platform::rel(0x807C_96C4u32))) as usize);
        write_f32(this + 0x4D8, field_7f83693c);
        chosen = (f64::from(global) * f64::from(field_7f83693c)) as f32;
    } else {
        write_u32(stack + 0x14, ((field_4 >> 8) & 0xFF).wrapping_add(1));
        let global_2 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_9700usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_9700usize) + 4)));
        write_u32(stack + 0x10, 0x4330_0000);
        let global_3 = read_f32(platform::rel(0x807C_96E4usize));
        let local_18 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
        write_f32(this + 0x4D8, (f64::from(fsubs(local_18, global_2)) / f64::from(global_3)) as f32);
        chosen = fsubs(local_18, global_2);
    }
    let global_4 = read_f32(platform::rel(0x807C_96E8usize));
    let global_5 = read_f32(platform::rel(0x807C_96F0usize));
    let global_6 = read_f32(platform::rel(0x807C_96E4usize));
    let field_38f = u32::from(read_u8(this + 0x38F));
    write_u32(stack + 0x14, (field_4 >> 4) & 0xF);
    let global_7 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_9700usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_9700usize) + 4)));
    write_u32(stack + 0x10, 0x4330_0000);
    let global_8 = read_f32(platform::rel(0x807C_96ECusize));
    let local_18_2 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    write_f32(this + 0xB4, global_5);
    write_u32(stack + 0x1C, fctiwz((f64::from((f64::from(global_6) * f64::from((f64::from(global_4) / f64::from(chosen)) as f32)) as f32) * f64::from((f64::from(global_8) * f64::from(fadds(f64::from(global_4), f64::from(fsubs(local_18_2, global_7))))) as f32)) as f32));
    let local_24 = read_u32(stack + 0x1C);
    write_u16(this + 0x4D0, local_24 as u16);
    if field_38f == 1 {
        let global_9 = read_f32(platform::rel(0x807C_96F4usize));
        write_f32(this + 0xB4, global_9);
    }
    write_u32(stack + 0x1C, (field_4 >> 16) & 0xF);
    let global_10 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_9700usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_9700usize) + 4)));
    write_u32(stack + 0x18, 0x4330_0000);
    let field_ac = read_f32(this + 0xAC);
    let local_20 = f64::from_bits((u64::from(read_u32(stack + 0x18)) << 32) | u64::from(read_u32(stack + 0x18 + 4)));
    let global_11 = read_f32(platform::rel(0x807C_96E4usize));
    let global_12 = read_f32(platform::rel(0x807C_96F8usize));
    let field_4d8 = read_f32(this + 0x4D8);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x4B8, field_ac);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(this + 0x4D4, (f64::from(global_12) * f64::from(field_4d8)) as f32);
    write_f32(this + 0xB4, fsubs(f64::from(field_b4), f64::from((f64::from(global_11) * f64::from(fsubs(local_20, global_10))) as f32)));
    write_f32(this + 0x4C0, fsubs(f64::from(field_b4), f64::from((f64::from(global_11) * f64::from(fsubs(local_20, global_10))) as f32)));
    write_f32(this + 0x4BC, fsubs(f64::from(field_b0), f64::from((f64::from(global_12) * f64::from(field_4d8)) as f32)));
    let method_call = platform::guest_fn!(platform::rel(0x8068_1B90usize), fn(u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, (field_4 >> 16) & 0xF, (field_4 >> 4) & 0xF, field_4, fsubs(f64::from(field_b4), f64::from((f64::from(global_11) * f64::from(fsubs(local_20, global_10))) as f32)), (f64::from(global_12) * f64::from(field_4d8)) as f32, global_12, field_b4, (f64::from(global_11) * f64::from(fsubs(local_20, global_10))) as f32);
    let field_4d4 = read_f32(this + 0x4D4);
    let global_13 = read_f32(platform::rel(0x807C_96FCusize));
    let method_call = platform::guest_fn!(0x800D_B740, fn(u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x3E4) as u32, this as u32, 0xFFFF_C000, 0, 0x0001_0000, 1, 1, field_4d4, global_13, -field_4d4, global_13, -field_4d4);
    let field_4c4 = read_u32(this + 0x4C4);
    let global_14 = u32::from(read_u8(0x8042_9D28));
    write_u8(this + 0x42E, global_14 as u8);
    if field_4c4.wrapping_sub(1) <= 2 {
        write_u8(this + 0x42B, 0xD);
    }
    write_u32(this + 0x420, 0x0001_0001);
    call2(0x800D_AE80, (this + 0x3E4) as u32, 0x0001_0000);
    let field_4b8 = read_f32(this + 0x4B8);
    write_f32(stack, field_4b8);
    let global_15 = read_u32(0x8042_9D40);
    let field_4bc = read_f32(this + 0x4BC);
    write_f32(stack + 4, field_4bc);
    let field_4d4_2 = read_f32(this + 0x4D4);
    write_f32(stack + 8, field_4d4_2);
    write_u32(stack + 0xC, 0);
    let result_4 = call2(0x8006_6890, global_15, stack as u32);
    write_u32(this + 0x4C8, result_4);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call2(method, (this + 0x394) as u32, platform::rel(0x8082_A768u32));
    1
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806819E0` (`d_basesNP`), 348 bytes.
pub unsafe fn step_through_801c0bd0_806819e0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = u32::from(read_u8(platform::rel(0x807C_96C4usize)));
    if global != 0 {
        let object_3e4 = read_u32(this + 0x3E4) as usize;
        let global_2 = read_f32(platform::rel(0x807C_9708usize));
        let method = read_u32(object_3e4 + 0x14) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, u32, f32) -> u32);
        method_call((this + 0x3E4) as u32, 0, 8, global_2);
    }
    let field_4c4 = read_u32(this + 0x4C4);
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    write_f32(stack + 0x20, field_ac);
    let field_4d8 = read_f32(this + 0x4D8);
    write_f32(stack + 0x24, field_b0);
    write_f32(stack + 0x28, field_b4);
    write_u16(stack + 0xC, field_100 as u16);
    write_u16(stack + 0xE, field_102 as u16);
    write_u16(stack + 0x10, field_104 as u16);
    if field_4c4 != 0 {
        let global_3 = read_f32(platform::rel(0x807C_96E8usize));
        write_f32(stack + 0x14, global_3);
        write_f32(stack + 0x18, global_3);
        write_f32(stack + 0x1C, global_3);
    } else {
        let global_4 = read_f32(platform::rel(0x807C_96E8usize));
        write_f32(stack + 0x14, field_4d8);
        write_f32(stack + 0x18, field_4d8);
        write_f32(stack + 0x1C, global_4);
    }
    let global_5 = read_f32(platform::rel(0x807C_96F8usize));
    let local_30 = read_f32(stack + 0x28);
    let local_2c = read_f32(stack + 0x24);
    let local_28 = read_f32(stack + 0x20);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_100, local_28, fsubs(f64::from(local_2c), f64::from((f64::from(global_5) * f64::from(field_4d8)) as f32)), local_30);
    let local_16 = u32::from(read_u16(stack + 0xE));
    write_u16(stack + 8, local_16 as u16);
    call2(0x8016_EDD0, (this + 0x7C) as u32, (stack + 8) as u32);
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 4, local_14 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let local_18 = u32::from(read_u16(stack + 0x10));
    write_u16(stack, local_18 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x478) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x478) as u32, (stack + 0x14) as u32);
    call2(0x8016_A1A0, (this + 0x478) as u32, 0);
    let object_478 = read_u32(this + 0x478) as usize;
    let method_2 = read_u32(object_478 + 0x14) as usize;
    call1(method_2, (this + 0x478) as u32);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80681B40` (`d_basesNP`), 76 bytes.
pub unsafe fn step_through_800daed0_80681b40(this: usize) -> u32 {
    call1(0x800D_AED0, (this + 0x3E4) as u32);
    let field_4c8 = read_u32(this + 0x4C8);
    if field_4c8 != 0xFFFF_FFFF {
        let global = read_u32(0x8042_9D40);
        call2(0x8006_6860, global, field_4c8);
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80681DD0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80681dd0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80681DE0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80681de0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80681DF0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80681df0() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80681E00` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_80169d20_80681e00(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_9D20, arg3.wrapping_add(0x478), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x458), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x3E4) != 0 {
            call2(0x800D_AE00, arg3.wrapping_add(0x3E4), 0);
        }
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80681E90` (`d_basesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_80681e90() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_D0A8usize));
    let global_2 = read_u32(platform::rel(0x807E_D0B4usize));
    let global_3 = read_u32(platform::rel(0x807E_D0ACusize));
    let global_4 = read_u32(platform::rel(0x807E_D0B0usize));
    let global_5 = read_u32(platform::rel(0x807E_D0B8usize));
    let global_6 = read_u32(platform::rel(0x807E_D0BCusize));
    let global_7 = read_u32(platform::rel(0x807E_D0C0usize));
    let global_8 = read_u32(platform::rel(0x807E_D0C4usize));
    let global_9 = read_u32(platform::rel(0x807E_D0C8usize));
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
    method_call(platform::rel(0x8082_A768u32), platform::rel(0x807E_D0D0u32), platform::rel(0x807E_D0C0u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_A768usize), platform::rel(0x807E_D0F0u32));
    write_u32(platform::rel(0x8082_A774usize), local_20);
    write_u32(platform::rel(0x8082_A778usize), local_24);
    write_u32(platform::rel(0x8082_A77Cusize), local_28);
    write_u32(platform::rel(0x8082_A780usize), local_14);
    write_u32(platform::rel(0x8082_A784usize), local_18);
    write_u32(platform::rel(0x8082_A788usize), local_1c);
    write_u32(platform::rel(0x8082_A78Cusize), local_8);
    write_u32(platform::rel(0x8082_A790usize), local_c);
    write_u32(platform::rel(0x8082_A794usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x8082_A768u32), platform::rel(0x8068_1FA0u32), platform::rel(0x8082_A758u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80682000` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80682000(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80682090` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80682090(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80682710` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_80064f50_80682710(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    write_u8(this + 0xAD5, 0xFF);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80682770` (`d_basesNP`), 236 bytes.
pub unsafe fn step_through_801c0bd0_80682770(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_9754usize));
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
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
    method_call((this + 0x7C) as u32, field_102, field_100, field_ac, fsubs(f64::from(field_b0), f64::from(global)), field_b4);
    let local_16 = u32::from(read_u16(stack + 0xE));
    write_u16(stack + 8, local_16 as u16);
    call2(0x8016_EDD0, (this + 0x7C) as u32, (stack + 8) as u32);
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 4, local_14 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let local_18 = u32::from(read_u16(stack + 0x10));
    write_u16(stack, local_18 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x9E0) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x9E0) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x9E0) as u32, 0);
    let object_9e0 = read_u32(this + 0x9E0) as usize;
    let method = read_u32(object_9e0 + 0x14) as usize;
    call1(method, (this + 0x9E0) as u32);
    call1(platform::rel(0x8068_2AA0usize), this as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806831E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806831e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806831F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806831f0() {
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806833B0` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_80169d20_806833b0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_9D20, arg3.wrapping_add(0xA60), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0xA20), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x9E0), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x9BC), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x9A0), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x92C) != 0 {
            call2(0x800D_AE00, arg3.wrapping_add(0x92C), 0);
        }
        call4(0x802D_CA98, arg3.wrapping_add(0x680), 0x8007_F810, 0xE4, 3);
        call4(0x802D_CA98, arg3.wrapping_add(0x3D4), 0x8007_F810, 0xE4, 3);
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80683490` (`d_basesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_80683490() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_D300usize));
    let global_2 = read_u32(platform::rel(0x807E_D30Cusize));
    let global_3 = read_u32(platform::rel(0x807E_D304usize));
    let global_4 = read_u32(platform::rel(0x807E_D308usize));
    let global_5 = read_u32(platform::rel(0x807E_D310usize));
    let global_6 = read_u32(platform::rel(0x807E_D314usize));
    let global_7 = read_u32(platform::rel(0x807E_D318usize));
    let global_8 = read_u32(platform::rel(0x807E_D31Cusize));
    let global_9 = read_u32(platform::rel(0x807E_D320usize));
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
    method_call(platform::rel(0x8082_A7A8u32), platform::rel(0x807E_D324u32), platform::rel(0x807E_D318u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_A7A8usize), platform::rel(0x807E_D348u32));
    write_u32(platform::rel(0x8082_A7B4usize), local_20);
    write_u32(platform::rel(0x8082_A7B8usize), local_24);
    write_u32(platform::rel(0x8082_A7BCusize), local_28);
    write_u32(platform::rel(0x8082_A7C0usize), local_14);
    write_u32(platform::rel(0x8082_A7C4usize), local_18);
    write_u32(platform::rel(0x8082_A7C8usize), local_1c);
    write_u32(platform::rel(0x8082_A7CCusize), local_8);
    write_u32(platform::rel(0x8082_A7D0usize), local_c);
    write_u32(platform::rel(0x8082_A7D4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x8082_A7A8u32), platform::rel(0x8068_35A0u32), platform::rel(0x8082_A798u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80683600` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80683600(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80683690` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80683690(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Stores 2 fields, starting at `+0x674`.
///
/// # Original (untabled)
/// - Address: `0x80683870` (`d_basesNP`), 12 bytes.
pub unsafe fn copy_into_674_80683870(this: usize, arg4: u32, arg5: u32) {
    write_u32(this + 0x674, arg4);
    write_u8(this + 0x348, arg5 as u8);
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80683880` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_virtual_80683880(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x280) as usize;
    call1(method, this as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0x284) as usize;
    call1(method_2, this as u32);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_3 + 0xD4) as usize;
    call2(method_3, this as u32, platform::rel(0x8082_A828u32));
    let object_394 = read_u32(this + 0x394) as usize;
    let method_4 = read_u32(object_394 + 0x1C) as usize;
    call1(method_4, (this + 0x394) as u32);
    1
}

/// Calls `0x80683A60`.
///
/// # Original (untabled)
/// - Address: `0x806839B0` (`d_basesNP`), 68 bytes.
pub unsafe fn call_80683a60_806839b0(this: usize) -> u32 {
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x668, field_ac);
    write_f32(this + 0x66C, field_b0);
    write_f32(this + 0x670, field_b4);
    write_u32(this + 0x674, 0xFFFF_FFFF);
    let method_call = platform::guest_fn!(platform::rel(0x8068_3A60usize), fn(u32, f32, f32) -> u32);
    method_call(this as u32, field_b0, field_ac);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80683A00` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_8007fda0_80683a00(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x288) as usize;
    call1(method_2, this as u32);
    call1(0x8007_FDA0, (this + 0x584) as u32);
    1
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80683BF0` (`d_basesNP`), 336 bytes.
pub unsafe fn step_through_801c0bd0_80683bf0(this: usize) -> u32 {
    // The original's frame of 0xa0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 38]);
    let stack = locals.as_mut_ptr() as usize;
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_ac, field_b0, field_b4);
    let field_102 = u32::from(read_u16(this + 0x102));
    write_u16(stack + 8, field_102 as u16);
    call2(0x8016_EDD0, (this + 0x7C) as u32, (stack + 8) as u32);
    let object_348 = u32::from(read_u8(this + 0x348));
    let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
    let global = read_f32(platform::rel(0x807C_97D8usize));
    write_u32(stack + 0x74, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
    let global_2 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_97E0usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_97E0usize) + 4)));
    write_u32(stack + 0x70, 0x4330_0000);
    let global_3 = read_f32(platform::rel(0x807C_97BCusize));
    let local_78 = f64::from_bits((u64::from(read_u32(stack + 0x70)) << 32) | u64::from(read_u32(stack + 0x70 + 4)));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32, f32) -> u32);
    method_call((stack + 0x40) as u32, (f64::from(fsubs(local_78, global_2)) * f64::from(global_3)) as f32, global, global, global_2 as f32);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x40) as u32, (this + 0x7C) as u32);
    let field_100 = u32::from(read_u16(this + 0x100));
    write_u16(stack + 4, field_100 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let object_348_2 = u32::from(read_u8(this + 0x348));
    let global_4 = read_f32(platform::rel(0x807C_97D8usize));
    let field_7fbd3e60_2 = u32::from(read_u8(object_348_2.wrapping_sub(0x7FBD_3E60) as usize));
    write_u32(stack + 0x78, 0x4330_0000);
    let global_5 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_97E0usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_97E0usize) + 4)));
    let global_6 = read_f32(platform::rel(0x807C_97BCusize));
    write_u32(stack + 0x7C, (0u32.wrapping_sub(field_7fbd3e60_2 as i8 as u32)) ^ 0x8000_0000);
    let local_80 = f64::from_bits((u64::from(read_u32(stack + 0x78)) << 32) | u64::from(read_u32(stack + 0x78 + 4)));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32, f32) -> u32);
    method_call((stack + 0x10) as u32, (f64::from(fsubs(local_80, global_5)) * f64::from(global_6)) as f32, global_4, global_4, global_5 as f32);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x10) as u32, (this + 0x7C) as u32);
    let field_104 = u32::from(read_u16(this + 0x104));
    write_u16(stack, field_104 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x544) as u32, (this + 0x7C) as u32);
    let result_10 = call2(0x8016_A150, (this + 0x544) as u32, (this + 0xDC) as u32);
    result_10
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80683DA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80683da0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80683DB0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80683db0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80683DC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80683dc0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80683DD0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80683dd0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80683DE0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80683de0() {
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80683DF0` (`d_basesNP`), 92 bytes.
pub unsafe fn call_slot_d4_80683df0(this: usize) -> u32 {
    let field_674 = read_u32(this + 0x674);
    if field_674 == 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        let result = call2(method, this as u32, platform::rel(0x8082_A868u32));
        return result;
    }
    if (field_674 as i32) <= 0 {
        return this as u32;
    }
    write_u32(this + 0x674, field_674.wrapping_sub(1));
    this as u32
}

/// Calls `0x80683B00`.
///
/// # Original (untabled)
/// - Address: `0x80683E30` (`d_basesNP`), 28 bytes.
pub unsafe fn call_80683b00_80683e30(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_97D8usize));
    let global_2 = read_f32(platform::rel(0x807C_97E8usize));
    write_f32(this + 0xEC, global);
    write_f32(this + 0x114, global_2);
    let method_call = platform::guest_fn!(platform::rel(0x8068_3B00usize), fn(u32, f32) -> u32);
    let result = method_call(this as u32, global);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80683E50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80683e50() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80683E60` (`d_basesNP`), 100 bytes.
pub unsafe fn step_through_8006cde0_80683e60(this: usize) -> u32 {
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    call1(platform::rel(0x8068_3B80usize), this as u32);
    let object_348 = u32::from(read_u8(this + 0x348));
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
    write_u16(this + 0x104, (field_104.wrapping_add(((field_7fbd3e60 as i8 as u32).wrapping_mul(0x60)) as i16 as u32)) as u16);
    0x8042_C1A0
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80683ED0` (`d_basesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_80683ed0() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_D730usize));
    let global_2 = read_u32(platform::rel(0x807E_D734usize));
    let global_3 = read_u32(platform::rel(0x807E_D738usize));
    let global_4 = read_u32(platform::rel(0x807E_D73Cusize));
    let global_5 = read_u32(platform::rel(0x807E_D740usize));
    let global_6 = read_u32(platform::rel(0x807E_D744usize));
    let global_7 = read_u32(platform::rel(0x807E_D748usize));
    let global_8 = read_u32(platform::rel(0x807E_D74Cusize));
    let global_9 = read_u32(platform::rel(0x807E_D750usize));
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
    method_call(platform::rel(0x8082_A7E8u32), platform::rel(0x807E_D79Cu32), platform::rel(0x807E_D748u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_A7E8usize), platform::rel(0x807E_D7F8u32));
    write_u32(platform::rel(0x8082_A7F4usize), local_68);
    write_u32(platform::rel(0x8082_A7F8usize), local_6c);
    write_u32(platform::rel(0x8082_A7FCusize), local_70);
    write_u32(platform::rel(0x8082_A800usize), local_5c);
    write_u32(platform::rel(0x8082_A804usize), local_60);
    write_u32(platform::rel(0x8082_A808usize), local_64);
    write_u32(platform::rel(0x8082_A80Cusize), local_50);
    write_u32(platform::rel(0x8082_A810usize), local_54);
    write_u32(platform::rel(0x8082_A814usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_A7E8u32), platform::rel(0x8068_4150u32), platform::rel(0x8082_A7D8u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x807E_D754usize));
    let global_11 = read_u32(platform::rel(0x807E_D758usize));
    let global_12 = read_u32(platform::rel(0x807E_D75Cusize));
    let global_13 = read_u32(platform::rel(0x807E_D760usize));
    let global_14 = read_u32(platform::rel(0x807E_D764usize));
    let global_15 = read_u32(platform::rel(0x807E_D768usize));
    let global_16 = read_u32(platform::rel(0x807E_D76Cusize));
    let global_17 = read_u32(platform::rel(0x807E_D770usize));
    let global_18 = read_u32(platform::rel(0x807E_D774usize));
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
    method_call(platform::rel(0x8082_A828u32), platform::rel(0x807E_D7BCu32), platform::rel(0x807E_D76Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_A828usize), platform::rel(0x807E_D7F8u32));
    write_u32(platform::rel(0x8082_A834usize), local_44);
    write_u32(platform::rel(0x8082_A838usize), local_48);
    write_u32(platform::rel(0x8082_A83Cusize), local_4c);
    write_u32(platform::rel(0x8082_A840usize), local_38);
    write_u32(platform::rel(0x8082_A844usize), local_3c);
    write_u32(platform::rel(0x8082_A848usize), local_40);
    write_u32(platform::rel(0x8082_A84Cusize), local_2c);
    write_u32(platform::rel(0x8082_A850usize), local_30);
    write_u32(platform::rel(0x8082_A854usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_A828u32), platform::rel(0x8068_4150u32), platform::rel(0x8082_A818u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x807E_D778usize));
    let global_20 = read_u32(platform::rel(0x807E_D77Cusize));
    let global_21 = read_u32(platform::rel(0x807E_D780usize));
    let global_22 = read_u32(platform::rel(0x807E_D784usize));
    let global_23 = read_u32(platform::rel(0x807E_D788usize));
    let global_24 = read_u32(platform::rel(0x807E_D78Cusize));
    let global_25 = read_u32(platform::rel(0x807E_D790usize));
    let global_26 = read_u32(platform::rel(0x807E_D794usize));
    let global_27 = read_u32(platform::rel(0x807E_D798usize));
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
    method_call(platform::rel(0x8082_A868u32), platform::rel(0x807E_D7D8u32), platform::rel(0x807E_D790u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_A868usize), platform::rel(0x807E_D7F8u32));
    write_u32(platform::rel(0x8082_A874usize), local_20);
    write_u32(platform::rel(0x8082_A878usize), local_24);
    write_u32(platform::rel(0x8082_A87Cusize), local_28);
    write_u32(platform::rel(0x8082_A880usize), local_14);
    write_u32(platform::rel(0x8082_A884usize), local_18);
    write_u32(platform::rel(0x8082_A888usize), local_1c);
    write_u32(platform::rel(0x8082_A88Cusize), global_19);
    write_u32(platform::rel(0x8082_A890usize), local_c);
    write_u32(platform::rel(0x8082_A894usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8082_A868u32), platform::rel(0x8068_4150u32), platform::rel(0x8082_A858u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806841B0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806841b0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80684240` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80684240(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80684320` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_806837d0_80684320(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(platform::rel(0x8068_37D0usize), arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80684380` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80684380() -> u32 {
    let result = call1(0x8016_28C0, 0x6A8);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8068_4A30usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80684A90` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_8007f810_80684a90(arg3: u32, arg4: u32) {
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

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80684C40` (`d_basesNP`), 232 bytes.
pub unsafe fn step_through_80684d90_80684c40(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_9860usize));
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let field_b0_2 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let field_4 = read_u32(this + 4);
    let global_2 = read_f32(platform::rel(0x807C_980Cusize));
    write_f32(this + 0x690, field_ac);
    write_f32(this + 0x694, field_b0_2);
    write_f32(this + 0x698, field_b4);
    write_u32(this + 0x668, field_4);
    write_f32(this + 0x674, field_b0);
    write_f32(this + 0x670, field_b0);
    write_f32(this + 0x66C, field_b0);
    write_f32(this + 0x678, global);
    write_u8(this + 0x684, 0);
    write_u8(this + 0x685, 0);
    write_u8(this + 0x68F, 0xFF);
    write_f32(this + 0x67C, global_2);
    write_u8(this + 0x686, 0);
    write_u8(this + 0x68A, 0);
    write_u8(this + 0x687, 0);
    write_u8(this + 0x68B, 0);
    write_u8(this + 0x688, 0);
    write_u8(this + 0x68C, 0);
    write_u8(this + 0x689, 0);
    write_u8(this + 0x68D, 0);
    write_u8(this + 0x68E, 0);
    write_u32(this + 0x69C, 0);
    write_u32(this + 0x6A0, 0);
    let method_call = platform::guest_fn!(platform::rel(0x8068_4D90usize), fn(u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, platform::rel(0x807C_97F0u32), field_4, global, field_b0, field_b4, field_b0_2, field_ac);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x807C_9838u32));
    call1(0x8008_C330, (this + 0x148) as u32);
    write_u32(this + 0x680, 0);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80684D30` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_8007fda0_80684d30(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x288) as usize;
    call1(method_2, this as u32);
    call1(0x8007_FDA0, (this + 0x584) as u32);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80684F30` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80684f30(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80685300` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80685300() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80685310` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80685310() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80685320` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80685320() {
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80685330` (`d_basesNP`), 24 bytes.
pub unsafe fn copy_into_e8_80685330(this: usize) {
    let global = read_f32(platform::rel(0x807C_9860usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80685350` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80685350() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80685360` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80685360() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80685370` (`d_basesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_80685370() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_DD9Cusize));
    let global_2 = read_u32(platform::rel(0x807E_DDA0usize));
    let global_3 = read_u32(platform::rel(0x807E_DDA4usize));
    let global_4 = read_u32(platform::rel(0x807E_DDA8usize));
    let global_5 = read_u32(platform::rel(0x807E_DDACusize));
    let global_6 = read_u32(platform::rel(0x807E_DDB0usize));
    let global_7 = read_u32(platform::rel(0x807E_DDB4usize));
    let global_8 = read_u32(platform::rel(0x807E_DDB8usize));
    let global_9 = read_u32(platform::rel(0x807E_DDBCusize));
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
    method_call(platform::rel(0x8082_A8A8u32), platform::rel(0x807E_DDE4u32), platform::rel(0x807E_DDB4u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_A8A8usize), platform::rel(0x807E_DE20u32));
    write_u32(platform::rel(0x8082_A8B4usize), local_44);
    write_u32(platform::rel(0x8082_A8B8usize), local_48);
    write_u32(platform::rel(0x8082_A8BCusize), local_4c);
    write_u32(platform::rel(0x8082_A8C0usize), local_38);
    write_u32(platform::rel(0x8082_A8C4usize), local_3c);
    write_u32(platform::rel(0x8082_A8C8usize), local_40);
    write_u32(platform::rel(0x8082_A8CCusize), local_2c);
    write_u32(platform::rel(0x8082_A8D0usize), local_30);
    write_u32(platform::rel(0x8082_A8D4usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_A8A8u32), platform::rel(0x8068_5530u32), platform::rel(0x8082_A898u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x807E_DDC0usize));
    let global_11 = read_u32(platform::rel(0x807E_DDC4usize));
    let global_12 = read_u32(platform::rel(0x807E_DDC8usize));
    let global_13 = read_u32(platform::rel(0x807E_DDCCusize));
    let global_14 = read_u32(platform::rel(0x807E_DDD0usize));
    let global_15 = read_u32(platform::rel(0x807E_DDD4usize));
    let global_16 = read_u32(platform::rel(0x807E_DDD8usize));
    let global_17 = read_u32(platform::rel(0x807E_DDDCusize));
    let global_18 = read_u32(platform::rel(0x807E_DDE0usize));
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
    method_call(platform::rel(0x8082_A8E8u32), platform::rel(0x807E_DE04u32), platform::rel(0x807E_DDD8u32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_A8E8usize), platform::rel(0x807E_DE20u32));
    write_u32(platform::rel(0x8082_A8F4usize), local_20);
    write_u32(platform::rel(0x8082_A8F8usize), local_24);
    write_u32(platform::rel(0x8082_A8FCusize), local_28);
    write_u32(platform::rel(0x8082_A900usize), local_14);
    write_u32(platform::rel(0x8082_A904usize), local_18);
    write_u32(platform::rel(0x8082_A908usize), local_1c);
    write_u32(platform::rel(0x8082_A90Cusize), global_10);
    write_u32(platform::rel(0x8082_A910usize), local_c);
    write_u32(platform::rel(0x8082_A914usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8082_A8E8u32), platform::rel(0x8068_5530u32), platform::rel(0x8082_A8D8u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80685590` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80685590(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80685620` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80685620(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80685870` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_80685870(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806859C0` (`d_basesNP`), 136 bytes.
pub unsafe fn destroy_806859c0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80685A50` (`d_basesNP`), 140 bytes.
pub unsafe fn destroy_80685a50(arg3: u32, arg4: u32) {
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

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80685AE0` (`d_basesNP`), 108 bytes.
pub unsafe fn destroy_80685ae0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x802B_E7C0, arg3.wrapping_add(0xC), 0xFFFF_FFFF);
            call2(0x802B_E7C0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80685C00` (`d_basesNP`), 120 bytes.
pub unsafe fn destroy_80685c00(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        let field_8 = read_u32(this + 8);
        write_u32(this, platform::rel(0x807E_DF70u32));
        if field_8 != 0 {
            call2(0x802B_9290, field_8, platform::rel(0x807E_DF70u32));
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
/// - Address: `0x80685C80` (`d_basesNP`), 124 bytes.
pub unsafe fn destroy_80685c80(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        let field_8 = read_u32(this + 8);
        write_u32(this, platform::rel(0x807E_E144u32));
        if field_8 != 0 {
            if field_8 != 0 {
                call3(0x802B_9290, field_8.wrapping_sub(0x10), platform::rel(0x807E_E144u32), field_8);
            }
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
/// - Address: `0x80685D00` (`d_basesNP`), 176 bytes.
pub unsafe fn destroy_80685d00(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0xC) as u32) != 0 {
            let field_14 = read_u32(this + 0x14);
            write_u32(this + 0xC, platform::rel(0x807E_E144u32));
            if field_14 != 0 {
                if field_14 != 0 {
                    call3(0x802B_9290, field_14.wrapping_sub(0x10), platform::rel(0x807E_E144u32), field_14);
                }
                write_u32(this + 0x14, 0);
            }
        }
        if (this as u32) != 0 {
            let field_8 = read_u32(this + 8);
            write_u32(this, platform::rel(0x807E_DF70u32));
            if field_8 != 0 {
                call2(0x802B_9290, field_8, platform::rel(0x807E_DF70u32));
                write_u32(this + 8, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, this as u32);
        }
    }
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806860B0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_806860b0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call1(method, (this + 0x394) as u32);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806860C0` (`d_basesNP`), 20 bytes.
pub unsafe fn call_slot_18_806860c0(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x18) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x806861A0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_10_806861a0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806861D0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806861d0() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80686510` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80686510() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80686520` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80686520() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80686530` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80686530() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80686540` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80686540() {
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80686E10` (`d_basesNP`), 20 bytes.
pub unsafe fn call_slot_c_80686e10(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80686E30` (`d_basesNP`), 108 bytes.
pub unsafe fn step_through_virtual_80686e30(this: usize) -> u32 {
    let vtable = read_u32(this) as usize;
    let method = read_u32(vtable + 0x38) as usize;
    let result = call1(method, this as u32);
    let chosen: u32;
    if result != 0 {
        let vtable_2 = read_u32(this) as usize;
        let method_2 = read_u32(vtable_2 + 0x34) as usize;
        let result_2 = call1(method_2, this as u32);
        chosen = result_2;
    } else {
        let object_7c = read_u32(this + 0x7C) as usize;
        let vtable_3 = read_u32(object_7c) as usize;
        let method_3 = read_u32(vtable_3 + 0x14) as usize;
        let result_3 = call1(method_3, object_7c as u32);
        chosen = result_3;
    }
    chosen
}

/// Reads the field at `+0x7C`.
///
/// # Original (untabled)
/// - Address: `0x80686EA0` (`d_basesNP`), 24 bytes.
pub unsafe fn get_7c_80686ea0(this: usize) -> u32 {
    let field_7c = read_u32(this + 0x7C);
    ((((this + 0x40) as u32).wrapping_sub(field_7c)).leading_zeros()) >> 5
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80686EC0` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_virtual_80686ec0(this: usize) -> u32 {
    let vtable = read_u32(this) as usize;
    let method = read_u32(vtable + 0x38) as usize;
    let result = call1(method, this as u32);
    let chosen: u32;
    if result != 0 {
        let object_7c = read_u32(this + 0x7C) as usize;
        let vtable_2 = read_u32(object_7c) as usize;
        let method_2 = read_u32(vtable_2 + 0x14) as usize;
        let result_2 = call1(method_2, object_7c as u32);
        write_u32(this + 0x7C, (this + 4) as u32);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80686F20` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_18_80686f20(this: usize) -> u32 {
    write_u32(this + 0x7C, (this + 0x40) as u32);
    let object_40 = read_u32(this + 0x40) as usize;
    let method = read_u32(object_40 + 0x18) as usize;
    let result = call1(method, (this + 0x40) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80686F40` (`d_basesNP`), 20 bytes.
pub unsafe fn call_slot_2c_80686f40(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x2C) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80686F60` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_80686f60(this: usize) -> u32 {
    let object_4 = read_u32(this + 4) as usize;
    let method = read_u32(object_4 + 0x28) as usize;
    let result = call1(method, (this + 4) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80686F70` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_80686f70(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80686F80` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_80686f80(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x80686FE0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_80686fe0(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80686FF0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_80686ff0(this: usize) -> u32 {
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
/// - Address: `0x80687010` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_80687010(this: usize) -> u32 {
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
/// - Address: `0x80687030` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_80687030(this: usize) -> u32 {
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
/// - Address: `0x80687050` (`d_basesNP`), 20 bytes.
pub unsafe fn call_slot_20_80687050(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x20) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80687070` (`d_basesNP`), 20 bytes.
pub unsafe fn call_slot_24_80687070(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x24) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80687090` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_80687090(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x806870A0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_806870a0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x806870B0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_806870b0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806870C0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_806870c0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x806870D0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_806870d0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x806870E0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_806870e0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x806870F0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_806870f0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80687100` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_80687100(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80687330` (`d_basesNP`), 80 bytes.
pub unsafe fn step_through_802b9250_80687330(this: usize, arg4: u32) -> u32 {
    write_u32(this + 4, arg4);
    let result = call1(0x802B_9250, arg4.wrapping_mul(0x14));
    write_u32(this + 8, result);
    let vtable = read_u32(this) as usize;
    let method = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method, this as u32, 0);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80687400` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80687400() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80687410` (`d_basesNP`), 168 bytes.
pub unsafe fn step_through_802b9250_80687410(this: usize, arg4: u32, arg5: u32) -> u32 {
    write_u32(this + 4, arg4);
    if arg5 != 0 {
        let result = call1(0x802B_9250, arg4.wrapping_add(0x10));
        let result_2 = call5(0x802D_C7E0, result, platform::rel(0x8068_74C0u32), 0, 1, arg4);
        write_u32(this + 8, result_2);
    } else {
        let result_3 = call1(0x802B_9250, arg4.wrapping_add(0x10));
        let result_4 = call5(0x802D_C7E0, result_3, platform::rel(0x8068_74C0u32), 0, 1, arg4);
        write_u32(this + 8, result_4);
    }
    let vtable = read_u32(this) as usize;
    let method = read_u32(vtable + 0x14) as usize;
    let result_5 = call2(method, this as u32, 0);
    result_5
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806874C0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_806874c0(this: usize) {
    write_u8(this, 0);
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806874D0` (`d_basesNP`), 212 bytes.
pub unsafe fn step_through_802b9270_806874d0(this: usize, arg4: u32, arg5: u32, arg6: u32) -> u32 {
    write_u32(this + 4, arg4);
    let chosen: u32;
    if arg5 == 0 {
        let global = read_u32(0x8042_AE10);
        chosen = global;
    } else {
        chosen = arg5;
    }
    if arg6 != 0 {
        let field_4 = read_u32(this + 4);
        let result = call3(0x802B_9270, field_4.wrapping_add(0x10), chosen, 4);
        let result_2 = call5(0x802D_C7E0, result, platform::rel(0x8068_74C0u32), 0, 1, field_4);
        write_u32(this + 8, result_2);
    } else {
        let field_4_2 = read_u32(this + 4);
        let result_3 = call3(0x802B_9270, field_4_2.wrapping_add(0x10), chosen, 4);
        let result_4 = call5(0x802D_C7E0, result_3, platform::rel(0x8068_74C0u32), 0, 1, field_4_2);
        write_u32(this + 8, result_4);
    }
    let vtable = read_u32(this) as usize;
    let method = read_u32(vtable + 0x14) as usize;
    let result_5 = call2(method, this as u32, chosen);
    result_5
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806875B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806875b0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806875C0` (`d_basesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_806875c0() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_E160usize));
    let global_2 = read_u32(platform::rel(0x807E_E16Cusize));
    let global_3 = read_u32(platform::rel(0x807E_E164usize));
    let global_4 = read_u32(platform::rel(0x807E_E168usize));
    let global_5 = read_u32(platform::rel(0x807E_E170usize));
    let global_6 = read_u32(platform::rel(0x807E_E174usize));
    let global_7 = read_u32(platform::rel(0x807E_E178usize));
    let global_8 = read_u32(platform::rel(0x807E_E17Cusize));
    let global_9 = read_u32(platform::rel(0x807E_E180usize));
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
    method_call(platform::rel(0x8082_A930u32), platform::rel(0x807E_E184u32), platform::rel(0x807E_E178u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_A930usize), platform::rel(0x807E_E1A4u32));
    write_u32(platform::rel(0x8082_A93Cusize), local_20);
    write_u32(platform::rel(0x8082_A940usize), local_24);
    write_u32(platform::rel(0x8082_A944usize), local_28);
    write_u32(platform::rel(0x8082_A948usize), local_14);
    write_u32(platform::rel(0x8082_A94Cusize), local_18);
    write_u32(platform::rel(0x8082_A950usize), local_1c);
    write_u32(platform::rel(0x8082_A954usize), local_8);
    write_u32(platform::rel(0x8082_A958usize), local_c);
    write_u32(platform::rel(0x8082_A95Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x8082_A930u32), platform::rel(0x8068_76D0u32), platform::rel(0x8082_A920u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80687730` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80687730(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806877C0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806877c0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Stores 9 fields, starting at `+0x104`.
///
/// # Original (untabled)
/// - Address: `0x806878F0` (`d_basesNP`), 160 bytes.
pub unsafe fn copy_into_104_806878f0(this: usize) -> f32 {
    // The original's frame of 0x10 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4 = read_u32(this + 4);
    write_u32(stack, 0x4330_0000);
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_98F8usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_98F8usize) + 4)));
    write_u32(stack + 4, (field_4 >> 16) & 0xFF);
    let global_2 = read_f32(platform::rel(0x807C_98E8usize));
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    write_u16(this + 0x104, 0x8000);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(this + 0xB0, fsubs(f64::from(field_b0), f64::from((f64::from(global_2) * f64::from(fsubs(local_8, global))) as f32)));
    if field_4 & 1 == 0 {
        let global_3 = read_f32(platform::rel(0x807C_98ECusize));
        let global_4 = read_u16(0x8042_B750) as i16 as u32;
        write_f32(this + 0xE8, global_3);
        write_u16(this + 0x550, global_4 as u16);
        write_u8(this + 0x348, 0);
    } else {
        let global_5 = read_f32(platform::rel(0x807C_98F0usize));
        let global_6 = read_u16(0x8042_B750) as i16 as u32;
        write_f32(this + 0xE8, global_5);
        write_u16(this + 0x550, 0u32.wrapping_sub(global_6) as u16);
        write_u8(this + 0x348, 1);
    }
    let global_7 = read_f32(platform::rel(0x807C_98F4usize));
    write_f32(this + 0xEC, global_7);
    (f64::from(global_2) * f64::from(fsubs(local_8, global))) as f32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80687990` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80687990() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806879A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806879a0() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806879B0` (`d_basesNP`), 156 bytes.
pub unsafe fn step_through_8016a340_806879b0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8016_A340, arg3.wrapping_add(0x540), 0xFFFF_FFFF);
            call4(0x802D_CA98, arg3.wrapping_add(0x3C0), 0x8016_A340, 0xC, 0x20);
            call2(0x8016_A340, arg3.wrapping_add(0x3B4), 0xFFFF_FFFF);
            call2(0x8006_9060, arg3.wrapping_add(0x394), 0xFFFF_FFFF);
            call2(0x8006_42B0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80687A50` (`d_basesNP`), 152 bytes.
pub unsafe fn create_80687a50() -> u32 {
    let result = call1(0x8016_28C0, 0x560);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_6D60);
        call2(0x8006_9020, result.wrapping_add(0x394), 0x8030_6D60);
        write_u32(result.wrapping_add(0x3B0) as usize, 0);
        call1(0x8016_A2F0, result.wrapping_add(0x3B4));
        call5(0x802D_C9A0, result.wrapping_add(0x3C0), 0x8016_A2F0, 0x8016_A340, 0xC, 0x20);
        call1(0x8016_A2F0, result.wrapping_add(0x540));
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_E2D8u32));
    }
    result
}

/// Calls `0x8006CDE0`.
///
/// # Original (untabled)
/// - Address: `0x80687C70` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_8006cde0_80687c70(arg3: u32) -> u32 {
    let result = call1(0x8006_CDE0, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80687C80` (`d_basesNP`), 156 bytes.
pub unsafe fn step_through_8016a340_80687c80(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8016_A340, arg3.wrapping_add(0x540), 0xFFFF_FFFF);
            call4(0x802D_CA98, arg3.wrapping_add(0x3C0), 0x8016_A340, 0xC, 0x20);
            call2(0x8016_A340, arg3.wrapping_add(0x3B4), 0xFFFF_FFFF);
            call2(0x8006_9060, arg3.wrapping_add(0x394), 0xFFFF_FFFF);
            call2(0x8006_42B0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80687D20` (`d_basesNP`), 152 bytes.
pub unsafe fn create_80687d20() -> u32 {
    let result = call1(0x8016_28C0, 0x560);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_6D60);
        call2(0x8006_9020, result.wrapping_add(0x394), 0x8030_6D60);
        write_u32(result.wrapping_add(0x3B0) as usize, 0);
        call1(0x8016_A2F0, result.wrapping_add(0x3B4));
        call5(0x802D_C9A0, result.wrapping_add(0x3C0), 0x8016_A2F0, 0x8016_A340, 0xC, 0x20);
        call1(0x8016_A2F0, result.wrapping_add(0x540));
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_E3C8u32));
    }
    result
}

/// Stores 12 fields, starting at `+0x104`.
///
/// # Original (untabled)
/// - Address: `0x80687DC0` (`d_basesNP`), 184 bytes.
pub unsafe fn copy_into_104_80687dc0(this: usize) -> f32 {
    // The original's frame of 0x10 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4 = read_u32(this + 4);
    write_u32(stack, 0x4330_0000);
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_9948usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_9948usize) + 4)));
    write_u32(stack + 4, (field_4 >> 16) & 0xFF);
    let global_2 = read_f32(platform::rel(0x807C_9928usize));
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    write_u16(this + 0x104, 0xC000);
    let field_ac = read_f32(this + 0xAC);
    write_f32(this + 0xAC, fadds(f64::from(field_ac), f64::from((f64::from(global_2) * f64::from(fsubs(local_8, global))) as f32)));
    if field_4 & 1 == 0 {
        let global_3 = read_f32(platform::rel(0x807C_992Cusize));
        let global_4 = read_u16(0x8042_B750) as i16 as u32;
        write_f32(this + 0xEC, global_3);
        write_u16(this + 0x550, global_4 as u16);
    } else {
        let global_5 = read_f32(platform::rel(0x807C_9930usize));
        let global_6 = read_u16(0x8042_B750) as i16 as u32;
        write_f32(this + 0xEC, global_5);
        write_u16(this + 0x550, 0u32.wrapping_sub(global_6) as u16);
    }
    let global_7 = read_f32(platform::rel(0x807C_9934usize));
    let global_8 = read_f32(platform::rel(0x807C_9938usize));
    let global_9 = read_f32(platform::rel(0x807C_993Cusize));
    let global_10 = read_f32(platform::rel(0x807C_9930usize));
    let global_11 = read_f32(platform::rel(0x807C_9940usize));
    write_f32(this + 0x114, global_7);
    write_f32(this + 0xF4, global_8);
    write_f32(this + 0xF8, global_9);
    write_f32(this + 0xFC, global_10);
    write_f32(this + 0xE8, global_11);
    write_u8(this + 0x348, 0);
    global_10
}

/// Calls `0x8006CDE0`.
///
/// # Original (untabled)
/// - Address: `0x80687E80` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_8006cde0_80687e80(arg3: u32) -> u32 {
    let result = call1(0x8006_CDE0, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80687E90` (`d_basesNP`), 156 bytes.
pub unsafe fn step_through_8016a340_80687e90(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8016_A340, arg3.wrapping_add(0x540), 0xFFFF_FFFF);
            call4(0x802D_CA98, arg3.wrapping_add(0x3C0), 0x8016_A340, 0xC, 0x20);
            call2(0x8016_A340, arg3.wrapping_add(0x3B4), 0xFFFF_FFFF);
            call2(0x8006_9060, arg3.wrapping_add(0x394), 0xFFFF_FFFF);
            call2(0x8006_42B0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80687F30` (`d_basesNP`), 152 bytes.
pub unsafe fn create_80687f30() -> u32 {
    let result = call1(0x8016_28C0, 0x560);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_6D60);
        call2(0x8006_9020, result.wrapping_add(0x394), 0x8030_6D60);
        write_u32(result.wrapping_add(0x3B0) as usize, 0);
        call1(0x8016_A2F0, result.wrapping_add(0x3B4));
        call5(0x802D_C9A0, result.wrapping_add(0x3C0), 0x8016_A2F0, 0x8016_A340, 0xC, 0x20);
        call1(0x8016_A2F0, result.wrapping_add(0x540));
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_E4B8u32));
    }
    result
}

/// Stores 9 fields, starting at `+0x104`.
///
/// # Original (untabled)
/// - Address: `0x80687FD0` (`d_basesNP`), 156 bytes.
pub unsafe fn copy_into_104_80687fd0(this: usize) -> f32 {
    // The original's frame of 0x10 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4 = read_u32(this + 4);
    write_u32(stack, 0x4330_0000);
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_9960usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_9960usize) + 4)));
    write_u32(stack + 4, (field_4 >> 16) & 0xFF);
    let global_2 = read_f32(platform::rel(0x807C_9950usize));
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    write_u16(this + 0x104, 0);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(this + 0xB0, fsubs(f64::from(field_b0), f64::from((f64::from(global_2) * f64::from(fsubs(local_8, global))) as f32)));
    if field_4 & 1 == 0 {
        let global_3 = read_f32(platform::rel(0x807C_9954usize));
        let global_4 = read_u16(0x8042_B750) as i16 as u32;
        write_f32(this + 0xE8, global_3);
        write_u16(this + 0x550, 0u32.wrapping_sub(global_4) as u16);
        write_u8(this + 0x348, 0);
    } else {
        let global_5 = read_f32(platform::rel(0x807C_9958usize));
        let global_6 = read_u16(0x8042_B750) as i16 as u32;
        write_f32(this + 0xE8, global_5);
        write_u16(this + 0x550, global_6 as u16);
        write_u8(this + 0x348, 1);
    }
    let global_7 = read_f32(platform::rel(0x807C_995Cusize));
    write_f32(this + 0xEC, global_7);
    (f64::from(global_2) * f64::from(fsubs(local_8, global))) as f32
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80688070` (`d_basesNP`), 156 bytes.
pub unsafe fn step_through_8016a340_80688070(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8016_A340, arg3.wrapping_add(0x540), 0xFFFF_FFFF);
            call4(0x802D_CA98, arg3.wrapping_add(0x3C0), 0x8016_A340, 0xC, 0x20);
            call2(0x8016_A340, arg3.wrapping_add(0x3B4), 0xFFFF_FFFF);
            call2(0x8006_9060, arg3.wrapping_add(0x394), 0xFFFF_FFFF);
            call2(0x8006_42B0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80688110` (`d_basesNP`), 204 bytes.
pub unsafe fn create_80688110() -> u32 {
    let result = call1(0x8016_28C0, 0x7D0);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_E5F8u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x807E_E5F8u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_A2F0, result.wrapping_add(0x544));
        write_u32(result.wrapping_add(0x56C) as usize, 0);
        write_u32(result.wrapping_add(0x570) as usize, 0);
        call1(0x802D_7AA0, result.wrapping_add(0x580));
        write_u32(result.wrapping_add(0x580) as usize, 0x8032_9958);
        write_u32(result.wrapping_add(0x694) as usize, 0);
        write_u32(result.wrapping_add(0x698) as usize, 0);
        write_u8(result.wrapping_add(0x69C) as usize, 0);
        write_u8(result.wrapping_add(0x69D) as usize, 0);
        write_u32(result.wrapping_add(0x6A0) as usize, 0);
        write_u32(result.wrapping_add(0x6A4) as usize, 0);
        call1(0x802D_7AA0, result.wrapping_add(0x6A8));
        write_u32(result.wrapping_add(0x6A8) as usize, 0x8032_9958);
        write_u32(result.wrapping_add(0x7BC) as usize, 0);
        write_u32(result.wrapping_add(0x7C0) as usize, 0);
        write_u8(result.wrapping_add(0x7C4) as usize, 0);
        write_u8(result.wrapping_add(0x7C5) as usize, 0);
        write_u32(result.wrapping_add(0x7C8) as usize, 0);
        write_u32(result.wrapping_add(0x7CC) as usize, 0);
    }
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806881E0` (`d_basesNP`), 172 bytes.
pub unsafe fn step_through_80688290_806881e0(this: usize) -> u32 {
    call1(platform::rel(0x8068_8290usize), this as u32);
    let global = read_f32(platform::rel(0x807C_9990usize));
    let global_2 = read_f32(platform::rel(0x807C_9994usize));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x114, global);
    write_f32(this + 0xF8, global_2);
    write_f32(this + 0x574, field_ac);
    write_f32(this + 0x578, field_b0);
    write_f32(this + 0x57C, field_b4);
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x148) as u32, this as u32, platform::rel(0x807C_9968u32), field_b0, field_ac, global_2, global);
    call1(0x8008_C330, (this + 0x148) as u32);
    let global_3 = read_f32(platform::rel(0x807C_9998usize));
    write_f32(this + 0xE8, global_3);
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_3);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x8082_A970u32));
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x806885E0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_806885e0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806886F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806886f0() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80688700` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80688700() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80688710` (`d_basesNP`), 264 bytes.
pub unsafe fn step_through_800b8700_80688710(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_99A0usize));
    let global_2 = read_f32(platform::rel(0x807C_999Cusize));
    let field_b4 = read_f32(this + 0xB4);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(stack + 0xC, field_ac);
    let global_3 = read_f32(platform::rel(0x807C_9998usize));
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
    let result = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, platform::rel(0x807C_9968u32), global, fsubs(f64::from(field_b0), f64::from(global_2)), field_ac, field_b4);
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x8068_8820u32), 0x3C, 1);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80688970` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80688970() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80688980` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80688980() {
}

/// Stores 8 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x806889F0` (`d_basesNP`), 56 bytes.
pub unsafe fn copy_into_e8_806889f0(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x807C_9998usize));
    let global_2 = read_f32(platform::rel(0x807C_99C8usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_f32(this + 0xF4, global);
    write_f32(this + 0xF8, global_2);
    write_f32(this + 0xFC, global);
    write_f32(this + 0x560, global);
    write_u32(this + 0x550, 0);
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80688A30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80688a30() {
}

/// Stores 5 fields, starting at `+0x564`.
///
/// # Original (untabled)
/// - Address: `0x80688B50` (`d_basesNP`), 52 bytes.
pub unsafe fn copy_into_564_80688b50(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x807C_99D4usize));
    let field_578 = read_f32(this + 0x578);
    let global_2 = read_f32(platform::rel(0x807C_9998usize));
    write_u16(this + 0x564, 0);
    write_u16(this + 0x566, 0);
    write_f32(this + 0xEC, global_2);
    write_f32(this + 0x55C, fadds(f64::from(global), f64::from(field_578)));
    write_u32(this + 0x550, 0);
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80688B90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80688b90() {
}

/// Stores 5 fields, starting at `+0x554`.
///
/// # Original (untabled)
/// - Address: `0x80688D10` (`d_basesNP`), 48 bytes.
pub unsafe fn copy_into_554_80688d10(this: usize) -> f32 {
    write_u32(this + 0x554, 0);
    let global = read_f32(platform::rel(0x807C_9998usize));
    let global_2 = read_f32(platform::rel(0x807C_99F4usize));
    let global_3 = read_f32(platform::rel(0x807C_99F8usize));
    write_f32(this + 0xF4, global);
    write_f32(this + 0xF8, global_2);
    write_f32(this + 0xFC, global);
    write_f32(this + 0x560, global_3);
    global_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80688D40` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80688d40() {
}

/// Stores 4 fields, starting at `+0x564`.
///
/// # Original (untabled)
/// - Address: `0x80688DE0` (`d_basesNP`), 28 bytes.
pub unsafe fn copy_into_564_80688de0(this: usize) {
    let field_578 = read_f32(this + 0x578);
    write_u16(this + 0x564, 0);
    write_u16(this + 0x566, 0);
    write_f32(this + 0x55C, field_578);
    write_u32(this + 0x554, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80688E00` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80688e00() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80688FF0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80688ff0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80689180` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80689180() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80689190` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80689190() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806891A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806891a0() {
}

/// Calls `0x80097EA0`.
///
/// # Original (untabled)
/// - Address: `0x806891B0` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_80097ea0_806891b0(arg3: u32) -> u32 {
    call1(0x8009_7EA0, arg3);
    1
}

/// Calls `0x80097E50`.
///
/// # Original (untabled)
/// - Address: `0x806891E0` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_80097e50_806891e0(arg3: u32) -> u32 {
    call1(0x8009_7E50, arg3);
    1
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80689210` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_80689210() -> u32 {
    0
}

/// Calls `0x80096D00`.
///
/// # Original (untabled)
/// - Address: `0x80689220` (`d_basesNP`), 40 bytes.
pub unsafe fn call_80096d00_80689220(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let field_4 = read_u32(arg5 + 4);
    call2(0x8009_6D00, arg3, field_4);
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80689250` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_80689250() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80689260` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_80689260() -> u32 {
    0
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80689270` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_8016d4b0_80689270(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x6A8) as u32) != 0 {
            write_u32(this + 0x6A8, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x6A8) as u32, 0x8032_9958);
            if ((this + 0x6A8) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x6A8) as u32, 0);
            }
        }
        if ((this + 0x580) as u32) != 0 {
            write_u32(this + 0x580, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x580) as u32, 0x8032_9958);
            if ((this + 0x580) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x580) as u32, 0);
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

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80689350` (`d_basesNP`), 1388 bytes.
pub unsafe fn step_through_8015f7c0_80689350() -> u32 {
    // The original's frame of 0x120 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 70]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_E878usize));
    let global_2 = read_u32(platform::rel(0x807E_E87Cusize));
    let global_3 = read_u32(platform::rel(0x807E_E880usize));
    let global_4 = read_u32(platform::rel(0x807E_E884usize));
    let global_5 = read_u32(platform::rel(0x807E_E888usize));
    let global_6 = read_u32(platform::rel(0x807E_E88Cusize));
    let global_7 = read_u32(platform::rel(0x807E_E890usize));
    let global_8 = read_u32(platform::rel(0x807E_E894usize));
    let global_9 = read_u32(platform::rel(0x807E_E898usize));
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
    method_call(platform::rel(0x8082_A970u32), platform::rel(0x807E_E974u32), platform::rel(0x807E_E890u32), global_8, global_7, global_6, global_5, global_4);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x8082_A970usize), platform::rel(0x807E_EA40u32));
    write_u32(platform::rel(0x8082_A97Cusize), local_f8);
    write_u32(platform::rel(0x8082_A980usize), local_fc);
    write_u32(platform::rel(0x8082_A984usize), local_100);
    write_u32(platform::rel(0x8082_A988usize), local_ec);
    write_u32(platform::rel(0x8082_A98Cusize), local_f0);
    write_u32(platform::rel(0x8082_A990usize), local_f4);
    write_u32(platform::rel(0x8082_A994usize), local_e0);
    write_u32(platform::rel(0x8082_A998usize), local_e4);
    write_u32(platform::rel(0x8082_A99Cusize), local_e8);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_A970u32), platform::rel(0x8068_98C0u32), platform::rel(0x8082_A960u32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_10 = read_u32(platform::rel(0x807E_E89Cusize));
    let global_11 = read_u32(platform::rel(0x807E_E8A0usize));
    let global_12 = read_u32(platform::rel(0x807E_E8A4usize));
    let global_13 = read_u32(platform::rel(0x807E_E8A8usize));
    let global_14 = read_u32(platform::rel(0x807E_E8ACusize));
    let global_15 = read_u32(platform::rel(0x807E_E8B0usize));
    let global_16 = read_u32(platform::rel(0x807E_E8B4usize));
    let global_17 = read_u32(platform::rel(0x807E_E8B8usize));
    let global_18 = read_u32(platform::rel(0x807E_E8BCusize));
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
    method_call(platform::rel(0x8082_A9B0u32), platform::rel(0x807E_E990u32), platform::rel(0x807E_E8B4u32), global_17, global_16, global_15, global_14, global_13);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x8082_A9B0usize), platform::rel(0x807E_EA40u32));
    write_u32(platform::rel(0x8082_A9BCusize), local_d4);
    write_u32(platform::rel(0x8082_A9C0usize), local_d8);
    write_u32(platform::rel(0x8082_A9C4usize), local_dc);
    write_u32(platform::rel(0x8082_A9C8usize), local_c8);
    write_u32(platform::rel(0x8082_A9CCusize), local_cc);
    write_u32(platform::rel(0x8082_A9D0usize), local_d0);
    write_u32(platform::rel(0x8082_A9D4usize), local_bc);
    write_u32(platform::rel(0x8082_A9D8usize), local_c0);
    write_u32(platform::rel(0x8082_A9DCusize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_A9B0u32), platform::rel(0x8068_98C0u32), platform::rel(0x8082_A9A0u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_19 = read_u32(platform::rel(0x807E_E8C0usize));
    let global_20 = read_u32(platform::rel(0x807E_E8C4usize));
    let global_21 = read_u32(platform::rel(0x807E_E8C8usize));
    let global_22 = read_u32(platform::rel(0x807E_E8CCusize));
    let global_23 = read_u32(platform::rel(0x807E_E8D0usize));
    let global_24 = read_u32(platform::rel(0x807E_E8D4usize));
    let global_25 = read_u32(platform::rel(0x807E_E8D8usize));
    let global_26 = read_u32(platform::rel(0x807E_E8DCusize));
    let global_27 = read_u32(platform::rel(0x807E_E8E0usize));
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
    method_call(platform::rel(0x8082_A9F0u32), platform::rel(0x807E_E9ACu32), platform::rel(0x807E_E8D8u32), global_26, global_25, global_24, global_23, global_22);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x8082_A9F0usize), platform::rel(0x807E_EA40u32));
    write_u32(platform::rel(0x8082_A9FCusize), local_b0);
    write_u32(platform::rel(0x8082_AA00usize), local_b4);
    write_u32(platform::rel(0x8082_AA04usize), local_b8);
    write_u32(platform::rel(0x8082_AA08usize), local_a4);
    write_u32(platform::rel(0x8082_AA0Cusize), local_a8);
    write_u32(platform::rel(0x8082_AA10usize), local_ac);
    write_u32(platform::rel(0x8082_AA14usize), local_98);
    write_u32(platform::rel(0x8082_AA18usize), local_9c);
    write_u32(platform::rel(0x8082_AA1Cusize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_A9F0u32), platform::rel(0x8068_98C0u32), platform::rel(0x8082_A9E0u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_28 = read_u32(platform::rel(0x807E_E8E4usize));
    let global_29 = read_u32(platform::rel(0x807E_E8E8usize));
    let global_30 = read_u32(platform::rel(0x807E_E8ECusize));
    let global_31 = read_u32(platform::rel(0x807E_E8F0usize));
    let global_32 = read_u32(platform::rel(0x807E_E8F4usize));
    let global_33 = read_u32(platform::rel(0x807E_E8F8usize));
    let global_34 = read_u32(platform::rel(0x807E_E8FCusize));
    let global_35 = read_u32(platform::rel(0x807E_E900usize));
    let global_36 = read_u32(platform::rel(0x807E_E904usize));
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
    method_call(platform::rel(0x8082_AA30u32), platform::rel(0x807E_E9CCu32), platform::rel(0x807E_E8FCu32), global_35, global_34, global_33, global_32, global_31);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_AA30usize), platform::rel(0x807E_EA40u32));
    write_u32(platform::rel(0x8082_AA3Cusize), local_8c);
    write_u32(platform::rel(0x8082_AA40usize), local_90);
    write_u32(platform::rel(0x8082_AA44usize), local_94);
    write_u32(platform::rel(0x8082_AA48usize), local_80);
    write_u32(platform::rel(0x8082_AA4Cusize), local_84);
    write_u32(platform::rel(0x8082_AA50usize), local_88);
    write_u32(platform::rel(0x8082_AA54usize), local_74);
    write_u32(platform::rel(0x8082_AA58usize), local_78);
    write_u32(platform::rel(0x8082_AA5Cusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_AA30u32), platform::rel(0x8068_98C0u32), platform::rel(0x8082_AA20u32), local_78, local_74, local_88, local_84, local_80);
    let global_37 = read_u32(platform::rel(0x807E_E908usize));
    let global_38 = read_u32(platform::rel(0x807E_E90Cusize));
    let global_39 = read_u32(platform::rel(0x807E_E910usize));
    let global_40 = read_u32(platform::rel(0x807E_E914usize));
    let global_41 = read_u32(platform::rel(0x807E_E918usize));
    let global_42 = read_u32(platform::rel(0x807E_E91Cusize));
    let global_43 = read_u32(platform::rel(0x807E_E920usize));
    let global_44 = read_u32(platform::rel(0x807E_E924usize));
    let global_45 = read_u32(platform::rel(0x807E_E928usize));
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
    method_call(platform::rel(0x8082_AA70u32), platform::rel(0x807E_E9E8u32), platform::rel(0x807E_E920u32), global_44, global_43, global_42, global_41, global_40);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_AA70usize), platform::rel(0x807E_EA40u32));
    write_u32(platform::rel(0x8082_AA7Cusize), local_68);
    write_u32(platform::rel(0x8082_AA80usize), local_6c);
    write_u32(platform::rel(0x8082_AA84usize), local_70);
    write_u32(platform::rel(0x8082_AA88usize), local_5c);
    write_u32(platform::rel(0x8082_AA8Cusize), local_60);
    write_u32(platform::rel(0x8082_AA90usize), local_64);
    write_u32(platform::rel(0x8082_AA94usize), local_50);
    write_u32(platform::rel(0x8082_AA98usize), local_54);
    write_u32(platform::rel(0x8082_AA9Cusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_AA70u32), platform::rel(0x8068_98C0u32), platform::rel(0x8082_AA60u32), local_54, local_50, local_64, local_60, local_5c);
    let global_46 = read_u32(platform::rel(0x807E_E92Cusize));
    let global_47 = read_u32(platform::rel(0x807E_E930usize));
    let global_48 = read_u32(platform::rel(0x807E_E934usize));
    let global_49 = read_u32(platform::rel(0x807E_E938usize));
    let global_50 = read_u32(platform::rel(0x807E_E93Cusize));
    let global_51 = read_u32(platform::rel(0x807E_E940usize));
    let global_52 = read_u32(platform::rel(0x807E_E944usize));
    let global_53 = read_u32(platform::rel(0x807E_E948usize));
    let global_54 = read_u32(platform::rel(0x807E_E94Cusize));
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
    method_call(platform::rel(0x8082_AAB0u32), platform::rel(0x807E_EA08u32), platform::rel(0x807E_E944u32), global_53, global_52, global_51, global_50, global_49);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_AAB0usize), platform::rel(0x807E_EA40u32));
    write_u32(platform::rel(0x8082_AABCusize), local_44);
    write_u32(platform::rel(0x8082_AAC0usize), local_48);
    write_u32(platform::rel(0x8082_AAC4usize), local_4c);
    write_u32(platform::rel(0x8082_AAC8usize), local_38);
    write_u32(platform::rel(0x8082_AACCusize), local_3c);
    write_u32(platform::rel(0x8082_AAD0usize), local_40);
    write_u32(platform::rel(0x8082_AAD4usize), local_2c);
    write_u32(platform::rel(0x8082_AAD8usize), local_30);
    write_u32(platform::rel(0x8082_AADCusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_AAB0u32), platform::rel(0x8068_98C0u32), platform::rel(0x8082_AAA0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_55 = read_u32(platform::rel(0x807E_E950usize));
    let global_56 = read_u32(platform::rel(0x807E_E954usize));
    let global_57 = read_u32(platform::rel(0x807E_E958usize));
    let global_58 = read_u32(platform::rel(0x807E_E95Cusize));
    let global_59 = read_u32(platform::rel(0x807E_E960usize));
    let global_60 = read_u32(platform::rel(0x807E_E964usize));
    let global_61 = read_u32(platform::rel(0x807E_E968usize));
    let global_62 = read_u32(platform::rel(0x807E_E96Cusize));
    let global_63 = read_u32(platform::rel(0x807E_E970usize));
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
    method_call(platform::rel(0x8082_AAF0u32), platform::rel(0x807E_EA24u32), platform::rel(0x807E_E968u32), global_62, global_61, global_60, global_59, global_58);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_AAF0usize), platform::rel(0x807E_EA40u32));
    write_u32(platform::rel(0x8082_AAFCusize), local_20);
    write_u32(platform::rel(0x8082_AB00usize), local_24);
    write_u32(platform::rel(0x8082_AB04usize), local_28);
    write_u32(platform::rel(0x8082_AB08usize), local_14);
    write_u32(platform::rel(0x8082_AB0Cusize), local_18);
    write_u32(platform::rel(0x8082_AB10usize), local_1c);
    write_u32(platform::rel(0x8082_AB14usize), global_55);
    write_u32(platform::rel(0x8082_AB18usize), local_c);
    write_u32(platform::rel(0x8082_AB1Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_14 = method_call(platform::rel(0x8082_AAF0u32), platform::rel(0x8068_98C0u32), platform::rel(0x8082_AAE0u32), local_c, global_55, local_1c, local_18, local_14);
    result_14
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80689920` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80689920(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806899B0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806899b0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80689DC0` (`d_basesNP`), 252 bytes.
pub unsafe fn step_through_80689ab0_80689dc0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_9A18usize));
    let global_2 = read_f32(platform::rel(0x807C_9A1Cusize));
    let global_3 = read_f32(platform::rel(0x807C_9A14usize));
    let global_4 = read_f32(platform::rel(0x807C_9A20usize));
    let global_5 = read_f32(platform::rel(0x807C_9A24usize));
    write_f32(this + 0xB4, global_3);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, global_2);
    write_f32(this + 0x318, global_4);
    write_f32(this + 0x31C, global_5);
    let method_call = platform::guest_fn!(platform::rel(0x8068_9AB0usize), fn(u32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, global_4, global_2, global, global_3);
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x3FC, 0);
    write_u8(this + 0x46C, ((field_4 >> 4) & 0xF) as u8);
    let result_2 = call2(platform::rel(0x8068_9D40usize), this as u32, (field_4 >> 4) & 0xF);
    if result_2 == 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x18) as usize;
        call2(method, (this + 0x394) as u32, platform::rel(0x8082_AB30u32));
    }
    let global_6 = read_f32(platform::rel(0x807C_9A1Cusize));
    let global_7 = u32::from(read_u8(0x8042_9D28));
    write_u8(this + 0x44A, global_7 as u8);
    let global_8 = read_f32(platform::rel(0x807C_9A28usize));
    let global_9 = read_f32(platform::rel(0x807C_9A2Cusize));
    let global_10 = read_f32(platform::rel(0x807C_9A30usize));
    let method_call = platform::guest_fn!(0x800D_B180, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x400) as u32, this as u32, 0, 1, 0, global_6, global_6, global_8, global_9, global_10);
    write_u32(this + 0x43C, 4);
    call1(0x800D_AE80, (this + 0x400) as u32);
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80689EC0` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_80689ce0_80689ec0(this: usize) -> u32 {
    let field_3fc = read_u32(this + 0x3FC);
    if field_3fc != 0 {
        let result = call1(platform::rel(0x8068_9CE0usize), this as u32);
        if result != 0 {
            let object_394 = read_u32(this + 0x394) as usize;
            let method = read_u32(object_394 + 0x10) as usize;
            call1(method, (this + 0x394) as u32);
            let object_400 = read_u32(this + 0x400) as usize;
            let method_2 = read_u32(object_400 + 0xC) as usize;
            call1(method_2, (this + 0x400) as u32);
            return 1;
        }
        call2(0x8006_4D10, this as u32, 1);
    } else {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_3 = read_u32(object_394_2 + 0x10) as usize;
        call1(method_3, (this + 0x394) as u32);
        let object_400_2 = read_u32(this + 0x400) as usize;
        let method_4 = read_u32(object_400_2 + 0xC) as usize;
        call1(method_4, (this + 0x400) as u32);
    }
    1
}

/// Calls `0x800DAED0`.
///
/// # Original (untabled)
/// - Address: `0x80689FB0` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_800daed0_80689fb0(arg3: u32) -> u32 {
    call1(0x800D_AED0, arg3.wrapping_add(0x400));
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80689FE0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80689fe0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80689FF0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80689ff0() {
}

/// Calls `0x80689D40`.
///
/// # Original (untabled)
/// - Address: `0x8068A000` (`d_basesNP`), 8 bytes.
pub unsafe fn call_80689d40_8068a000(this: usize) -> u32 {
    let field_46c = u32::from(read_u8(this + 0x46C));
    let result = call2(platform::rel(0x8068_9D40usize), this as u32, field_46c);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8068A010` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8068a010() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8068A020` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8068a020() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8068A030` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8068a030() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8068A040` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_800dae00_8068a040(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x400) != 0 {
            call2(0x800D_AE00, arg3.wrapping_add(0x400), 0);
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
/// - Address: `0x8068A0D0` (`d_basesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_8068a0d0() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_EB90usize));
    let global_2 = read_u32(platform::rel(0x807E_EB94usize));
    let global_3 = read_u32(platform::rel(0x807E_EB98usize));
    let global_4 = read_u32(platform::rel(0x807E_EB9Cusize));
    let global_5 = read_u32(platform::rel(0x807E_EBA0usize));
    let global_6 = read_u32(platform::rel(0x807E_EBA4usize));
    let global_7 = read_u32(platform::rel(0x807E_EBA8usize));
    let global_8 = read_u32(platform::rel(0x807E_EBACusize));
    let global_9 = read_u32(platform::rel(0x807E_EBB0usize));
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
    method_call(platform::rel(0x8082_AB30u32), platform::rel(0x807E_EBD8u32), platform::rel(0x807E_EBA8u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_AB30usize), platform::rel(0x807E_EC14u32));
    write_u32(platform::rel(0x8082_AB3Cusize), local_44);
    write_u32(platform::rel(0x8082_AB40usize), local_48);
    write_u32(platform::rel(0x8082_AB44usize), local_4c);
    write_u32(platform::rel(0x8082_AB48usize), local_38);
    write_u32(platform::rel(0x8082_AB4Cusize), local_3c);
    write_u32(platform::rel(0x8082_AB50usize), local_40);
    write_u32(platform::rel(0x8082_AB54usize), local_2c);
    write_u32(platform::rel(0x8082_AB58usize), local_30);
    write_u32(platform::rel(0x8082_AB5Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_AB30u32), platform::rel(0x8068_A290u32), platform::rel(0x8082_AB20u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x807E_EBB4usize));
    let global_11 = read_u32(platform::rel(0x807E_EBB8usize));
    let global_12 = read_u32(platform::rel(0x807E_EBBCusize));
    let global_13 = read_u32(platform::rel(0x807E_EBC0usize));
    let global_14 = read_u32(platform::rel(0x807E_EBC4usize));
    let global_15 = read_u32(platform::rel(0x807E_EBC8usize));
    let global_16 = read_u32(platform::rel(0x807E_EBCCusize));
    let global_17 = read_u32(platform::rel(0x807E_EBD0usize));
    let global_18 = read_u32(platform::rel(0x807E_EBD4usize));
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
    method_call(platform::rel(0x8082_AB70u32), platform::rel(0x807E_EBF8u32), platform::rel(0x807E_EBCCu32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_AB70usize), platform::rel(0x807E_EC14u32));
    write_u32(platform::rel(0x8082_AB7Cusize), local_20);
    write_u32(platform::rel(0x8082_AB80usize), local_24);
    write_u32(platform::rel(0x8082_AB84usize), local_28);
    write_u32(platform::rel(0x8082_AB88usize), local_14);
    write_u32(platform::rel(0x8082_AB8Cusize), local_18);
    write_u32(platform::rel(0x8082_AB90usize), local_1c);
    write_u32(platform::rel(0x8082_AB94usize), global_10);
    write_u32(platform::rel(0x8082_AB98usize), local_c);
    write_u32(platform::rel(0x8082_AB9Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8082_AB70u32), platform::rel(0x8068_A290u32), platform::rel(0x8082_AB60u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8068A2F0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8068a2f0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8068A380` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8068a380(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8068A690` (`d_basesNP`), 256 bytes.
pub unsafe fn step_through_8068a860_8068a690(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x558, field_4 & 0xF);
    call1(platform::rel(0x8068_A860usize), this as u32);
    let global = read_f32(platform::rel(0x807C_9A48usize));
    let global_2 = read_f32(platform::rel(0x807C_9A44usize));
    let global_3 = read_f32(platform::rel(0x807C_9A50usize));
    let global_4 = read_f32(platform::rel(0x807C_9A4Cusize));
    write_f32(this + 0xDC, global_2);
    write_f32(this + 0xE0, global_2);
    write_f32(this + 0xE4, global_2);
    write_f32(this + 0xD0, global);
    write_f32(this + 0xD4, global_4);
    write_f32(this + 0xD8, global);
    write_f32(this + 0x320, global);
    write_f32(this + 0x324, global);
    write_f32(this + 0x318, global_3);
    write_f32(this + 0x31C, global_3);
    let method_call = platform::guest_fn!(0x800B_80E0, fn(u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x55C) as u32, 0, 0, global_4, global, global_2);
    let global_5 = read_f32(platform::rel(0x807C_9A54usize));
    let global_6 = read_f32(platform::rel(0x807C_9A58usize));
    let global_7 = read_f32(platform::rel(0x807C_9A4Cusize));
    let global_8 = read_f32(platform::rel(0x807C_9A48usize));
    let method_call = platform::guest_fn!(0x8007_FA40, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x460) as u32, this as u32, platform::rel(0x8068_AA60u32), platform::rel(0x8068_AA60u32), platform::rel(0x8068_AAC0u32), 1, 0, 0, global_5, global_6, global_7, global_8);
    let field_530 = read_u32(this + 0x530);
    write_u32(this + 0x530, field_530 | 0x24);
    call1(0x8007_F900, (this + 0x460) as u32);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call2(method, (this + 0x394) as u32, platform::rel(0x8082_ABB0u32));
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8068A7F0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_8068a7f0(this: usize) -> u32 {
    let object_3f0 = read_u32(this + 0x3F0) as usize;
    let method = read_u32(object_3f0 + 0x14) as usize;
    call1(method, (this + 0x3F0) as u32);
    1
}

/// Calls `0x800B81B0`.
///
/// # Original (untabled)
/// - Address: `0x8068A820` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800b81b0_8068a820(arg3: u32) -> u32 {
    let result = call1(0x800B_81B0, arg3.wrapping_add(0x55C));
    result
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x8068A830` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_8007f950_8068a830(arg3: u32) -> u32 {
    call1(0x8007_F950, arg3.wrapping_add(0x460));
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8068AB30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8068ab30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8068AB40` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8068ab40() {
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8068AB50` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_8068ab50(this: usize) -> u32 {
    let object_434 = read_u32(this + 0x434) as usize;
    let method = read_u32(object_434 + 0x14) as usize;
    let result = call1(method, (this + 0x434) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8068AC30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8068ac30() {
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8068ACA0` (`d_basesNP`), 388 bytes.
pub unsafe fn step_through_802d7b20_8068aca0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x55C) as u32) != 0 {
            if ((this + 0xC50) as u32) != 0 {
                if ((this + 0xC60) as u32) != 0 {
                    if ((this + 0xC60) as u32) != 0 {
                        call2(0x802D_7B20, (this + 0xC60) as u32, 0);
                    }
                }
            }
            if ((this + 0xB2C) as u32) != 0 {
                if ((this + 0xB3C) as u32) != 0 {
                    if ((this + 0xB3C) as u32) != 0 {
                        call2(0x802D_7B20, (this + 0xB3C) as u32, 0);
                    }
                }
            }
            if ((this + 0xA08) as u32) != 0 {
                if ((this + 0xA18) as u32) != 0 {
                    if ((this + 0xA18) as u32) != 0 {
                        call2(0x802D_7B20, (this + 0xA18) as u32, 0);
                    }
                }
            }
            if ((this + 0x8E4) as u32) != 0 {
                if ((this + 0x8F4) as u32) != 0 {
                    if ((this + 0x8F4) as u32) != 0 {
                        call2(0x802D_7B20, (this + 0x8F4) as u32, 0);
                    }
                }
            }
            if ((this + 0x7C0) as u32) != 0 {
                if ((this + 0x7D0) as u32) != 0 {
                    if ((this + 0x7D0) as u32) != 0 {
                        call2(0x802D_7B20, (this + 0x7D0) as u32, 0);
                    }
                }
            }
            if ((this + 0x688) as u32) != 0 {
                if ((this + 0x698) as u32) != 0 {
                    write_u32(this + 0x698, 0x8032_9958);
                    call2(0x8016_D4B0, (this + 0x698) as u32, 0x8032_9958);
                    if ((this + 0x698) as u32) != 0 {
                        call2(0x802D_7B20, (this + 0x698) as u32, 0);
                    }
                }
            }
            if ((this + 0x564) as u32) != 0 {
                if ((this + 0x574) as u32) != 0 {
                    if ((this + 0x574) as u32) != 0 {
                        call2(0x802D_7B20, (this + 0x574) as u32, 0);
                    }
                }
            }
        }
        call2(0x8007_F810, (this + 0x460) as u32, 0xFFFF_FFFF);
        call2(0x8016_76A0, (this + 0x434) as u32, 0xFFFF_FFFF);
        call2(0x8016_9D20, (this + 0x3F0) as u32, 0xFFFF_FFFF);
        call2(0x8006_9060, (this + 0x3D0) as u32, 0xFFFF_FFFF);
        call2(0x8006_71B0, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Calls `0x8016C890`.
///
/// # Original (untabled)
/// - Address: `0x8068AE30` (`d_basesNP`), 32 bytes.
pub unsafe fn forward_to_8016c890_8068ae30(arg3: u32, arg4: u32) -> u32 {
    let result = call5(0x8016_C890, platform::rel(0x807E_EF54u32), 0, arg4, 0, arg3.wrapping_add(4));
    result
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x8068AE50` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_8068ae50() -> u32 {
    0
}

/// Calls the virtual method in slot `+0xA0`.
///
/// # Original (untabled)
/// - Address: `0x8068AE60` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_a0_8068ae60(this: usize, arg4: u32) -> u32 {
    let object_10 = read_u32(this + 0x10) as usize;
    let method = read_u32(object_10 + 0xA0) as usize;
    let result = call6(method, (this + 0x10) as u32, platform::rel(0x807E_EF68u32), 0, arg4, 0, (this + 4) as u32);
    result
}

/// Calls the virtual method in slot `+0xB0`.
///
/// # Original (untabled)
/// - Address: `0x8068AE90` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_b0_8068ae90(this: usize, arg4: u32) -> u32 {
    let object_10 = read_u32(this + 0x10) as usize;
    let method = read_u32(object_10 + 0xB0) as usize;
    let result = call4(method, (this + 0x10) as u32, arg4, 0, (this + 4) as u32);
    result
}

/// Calls the virtual method in slot `+0xA0`.
///
/// # Original (untabled)
/// - Address: `0x8068AEB0` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_a0_8068aeb0(this: usize, arg4: u32) -> u32 {
    let object_10 = read_u32(this + 0x10) as usize;
    let method = read_u32(object_10 + 0xA0) as usize;
    let result = call6(method, (this + 0x10) as u32, platform::rel(0x807E_EF78u32), 0, arg4, 0, (this + 4) as u32);
    result
}

/// Calls the virtual method in slot `+0xB0`.
///
/// # Original (untabled)
/// - Address: `0x8068AEE0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_b0_8068aee0(this: usize, arg4: u32) -> u32 {
    let object_10 = read_u32(this + 0x10) as usize;
    let method = read_u32(object_10 + 0xB0) as usize;
    let result = call4(method, (this + 0x10) as u32, arg4, 0, (this + 4) as u32);
    result
}

/// Calls the virtual method in slot `+0xA0`.
///
/// # Original (untabled)
/// - Address: `0x8068AF00` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_a0_8068af00(this: usize, arg4: u32) -> u32 {
    let object_10 = read_u32(this + 0x10) as usize;
    let method = read_u32(object_10 + 0xA0) as usize;
    let result = call6(method, (this + 0x10) as u32, platform::rel(0x807E_EF8Cu32), 0, arg4, 0, (this + 4) as u32);
    result
}

/// Calls the virtual method in slot `+0xB0`.
///
/// # Original (untabled)
/// - Address: `0x8068AF30` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_b0_8068af30(this: usize, arg4: u32) -> u32 {
    let object_10 = read_u32(this + 0x10) as usize;
    let method = read_u32(object_10 + 0xB0) as usize;
    let result = call4(method, (this + 0x10) as u32, arg4, 0, (this + 4) as u32);
    result
}

/// Calls the virtual method in slot `+0xA0`.
///
/// # Original (untabled)
/// - Address: `0x8068AF50` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_a0_8068af50(this: usize, arg4: u32) -> u32 {
    let object_10 = read_u32(this + 0x10) as usize;
    let method = read_u32(object_10 + 0xA0) as usize;
    let result = call6(method, (this + 0x10) as u32, platform::rel(0x807E_EF9Cu32), 0, arg4, 0, (this + 4) as u32);
    result
}

/// Calls the virtual method in slot `+0xB0`.
///
/// # Original (untabled)
/// - Address: `0x8068AF80` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_b0_8068af80(this: usize, arg4: u32) -> u32 {
    let object_10 = read_u32(this + 0x10) as usize;
    let method = read_u32(object_10 + 0xB0) as usize;
    let result = call4(method, (this + 0x10) as u32, arg4, 0, (this + 4) as u32);
    result
}

/// Calls the virtual method in slot `+0xA0`.
///
/// # Original (untabled)
/// - Address: `0x8068AFA0` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_a0_8068afa0(this: usize, arg4: u32) -> u32 {
    let object_10 = read_u32(this + 0x10) as usize;
    let method = read_u32(object_10 + 0xA0) as usize;
    let result = call6(method, (this + 0x10) as u32, platform::rel(0x807E_EFACu32), 0, arg4, 0, (this + 4) as u32);
    result
}

/// Calls the virtual method in slot `+0xB0`.
///
/// # Original (untabled)
/// - Address: `0x8068AFD0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_b0_8068afd0(this: usize, arg4: u32) -> u32 {
    let object_10 = read_u32(this + 0x10) as usize;
    let method = read_u32(object_10 + 0xB0) as usize;
    let result = call4(method, (this + 0x10) as u32, arg4, 0, (this + 4) as u32);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x8068AFF0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_8068aff0(this: usize) -> u32 {
    let vtable = read_u32(this) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, this as u32);
    result
}

/// Calls the virtual method in slot `+0xA0`.
///
/// # Original (untabled)
/// - Address: `0x8068B000` (`d_basesNP`), 76 bytes.
pub unsafe fn call_slot_a0_8068b000(this: usize, arg4: u32) -> u32 {
    let object_10 = read_u32(this + 0x10) as usize;
    let method = read_u32(object_10 + 0xA0) as usize;
    call6(method, (this + 0x10) as u32, platform::rel(0x807E_EFBCu32), 0, arg4, 0, (this + 4) as u32);
    1
}

/// Calls the virtual method in slot `+0xA0`.
///
/// # Original (untabled)
/// - Address: `0x8068B050` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_a0_8068b050(this: usize, arg4: u32) -> u32 {
    let object_10 = read_u32(this + 0x10) as usize;
    let method = read_u32(object_10 + 0xA0) as usize;
    let result = call6(method, (this + 0x10) as u32, platform::rel(0x807E_EFD0u32), 0, arg4, 0, (this + 4) as u32);
    result
}

/// Calls the virtual method in slot `+0xB0`.
///
/// # Original (untabled)
/// - Address: `0x8068B080` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_b0_8068b080(this: usize, arg4: u32) -> u32 {
    let object_10 = read_u32(this + 0x10) as usize;
    let method = read_u32(object_10 + 0xB0) as usize;
    let result = call4(method, (this + 0x10) as u32, arg4, 0, (this + 4) as u32);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8068B0A0` (`d_basesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_8068b0a0() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_EEA0usize));
    let global_2 = read_u32(platform::rel(0x807E_EEA4usize));
    let global_3 = read_u32(platform::rel(0x807E_EEA8usize));
    let global_4 = read_u32(platform::rel(0x807E_EEACusize));
    let global_5 = read_u32(platform::rel(0x807E_EEB0usize));
    let global_6 = read_u32(platform::rel(0x807E_EEB4usize));
    let global_7 = read_u32(platform::rel(0x807E_EEB8usize));
    let global_8 = read_u32(platform::rel(0x807E_EEBCusize));
    let global_9 = read_u32(platform::rel(0x807E_EEC0usize));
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
    method_call(platform::rel(0x8082_ABB0u32), platform::rel(0x807E_EEE8u32), platform::rel(0x807E_EEB8u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_ABB0usize), platform::rel(0x807E_EF20u32));
    write_u32(platform::rel(0x8082_ABBCusize), local_44);
    write_u32(platform::rel(0x8082_ABC0usize), local_48);
    write_u32(platform::rel(0x8082_ABC4usize), local_4c);
    write_u32(platform::rel(0x8082_ABC8usize), local_38);
    write_u32(platform::rel(0x8082_ABCCusize), local_3c);
    write_u32(platform::rel(0x8082_ABD0usize), local_40);
    write_u32(platform::rel(0x8082_ABD4usize), local_2c);
    write_u32(platform::rel(0x8082_ABD8usize), local_30);
    write_u32(platform::rel(0x8082_ABDCusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_ABB0u32), platform::rel(0x8068_B260u32), platform::rel(0x8082_ABA0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x807E_EEC4usize));
    let global_11 = read_u32(platform::rel(0x807E_EEC8usize));
    let global_12 = read_u32(platform::rel(0x807E_EECCusize));
    let global_13 = read_u32(platform::rel(0x807E_EED0usize));
    let global_14 = read_u32(platform::rel(0x807E_EED4usize));
    let global_15 = read_u32(platform::rel(0x807E_EED8usize));
    let global_16 = read_u32(platform::rel(0x807E_EEDCusize));
    let global_17 = read_u32(platform::rel(0x807E_EEE0usize));
    let global_18 = read_u32(platform::rel(0x807E_EEE4usize));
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
    method_call(platform::rel(0x8082_ABF0u32), platform::rel(0x807E_EF04u32), platform::rel(0x807E_EEDCu32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_ABF0usize), platform::rel(0x807E_EF20u32));
    write_u32(platform::rel(0x8082_ABFCusize), local_20);
    write_u32(platform::rel(0x8082_AC00usize), local_24);
    write_u32(platform::rel(0x8082_AC04usize), local_28);
    write_u32(platform::rel(0x8082_AC08usize), local_14);
    write_u32(platform::rel(0x8082_AC0Cusize), local_18);
    write_u32(platform::rel(0x8082_AC10usize), local_1c);
    write_u32(platform::rel(0x8082_AC14usize), global_10);
    write_u32(platform::rel(0x8082_AC18usize), local_c);
    write_u32(platform::rel(0x8082_AC1Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8082_ABF0u32), platform::rel(0x8068_B260u32), platform::rel(0x8082_ABE0u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8068B2C0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8068b2c0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8068B350` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8068b350(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8068B510` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_8068b5f0_8068b510(this: usize) -> u32 {
    call1(platform::rel(0x8068_B5F0usize), this as u32);
    let global = read_f32(platform::rel(0x807C_9AFCusize));
    let global_2 = read_f32(platform::rel(0x807C_9B00usize));
    let global_3 = read_f32(platform::rel(0x807C_9A70usize));
    let global_4 = read_f32(platform::rel(0x807C_9B04usize));
    let global_5 = read_f32(platform::rel(0x807C_9B08usize));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(this + 0x114, global_2);
    write_f32(this + 0xF4, global_3);
    write_f32(this + 0xF8, global_4);
    write_f32(this + 0xFC, global_5);
    write_f32(this + 0x46C, field_ac);
    write_f32(this + 0x470, field_b0);
    write_f32(this + 0x474, field_b4);
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x148) as u32, this as u32, platform::rel(0x807C_9A8Cu32), field_b0, field_ac, global_5, global_4, global_3, global_2, global);
    let global_6 = read_f32(platform::rel(0x807C_9A70usize));
    let global_7 = read_f32(platform::rel(0x807C_9B0Cusize));
    write_u8(this + 0x36D, 0);
    write_f32(this + 0x320, global_6);
    write_f32(this + 0x324, global_6);
    write_f32(this + 0x318, global_7);
    write_f32(this + 0x31C, global_7);
    write_u32(this + 0x4A4, 0xB4);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, f32) -> u32);
    method_call((this + 0x394) as u32, platform::rel(0x8082_AC30u32), global_6);
    1
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8068B700` (`d_basesNP`), 260 bytes.
pub unsafe fn step_through_8068c030_8068b700(this: usize) -> u32 {
    let field_48c = read_u32(this + 0x48C);
    if field_48c != 0 {
        call1(platform::rel(0x8068_C030usize), this as u32);
        write_u32(this + 0x48C, 0);
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x8068_B860usize), this as u32);
    let field_47c = read_f32(this + 0x47C);
    let field_b0 = read_f32(this + 0xB0);
    let field_478 = read_f32(this + 0x478);
    let field_ac = read_f32(this + 0xAC);
    write_f32(this + 0x168, fsubs(f64::from(field_47c), f64::from(field_b0)));
    write_f32(this + 0x164, fsubs(f64::from(field_478), f64::from(field_ac)));
    let object_394_2 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394_2 + 0x28) as usize;
    let method_call = platform::guest_fn!(method_2, fn(u32, f32, f32, f32) -> u32);
    let result_4 = method_call((this + 0x394) as u32, field_478, fsubs(f64::from(field_47c), f64::from(field_b0)), field_47c);
    let vtable = read_u32(result_4 as usize) as usize;
    let method_3 = read_u32(vtable + 0x14) as usize;
    let result_5 = call2(method_3, result_4, platform::rel(0x8082_AC30u32));
    if (0u32.wrapping_sub(result_5) | result_5) >> 31 == 0 {
        let field_4a4 = read_u32(this + 0x4A4);
        if (field_4a4 as i32) > 0 {
            write_u32(this + 0x4A4, field_4a4.wrapping_sub(1));
            if (field_4a4.wrapping_sub(1) as i32) <= 0 {
                write_u32(this + 0x4A0, 1);
            }
        }
    }
    let field_4a0 = read_u32(this + 0x4A0);
    if field_4a0 != 0 {
        call2(0x8006_4F50, this as u32, 0);
    } else {
        let result_7 = call1(platform::rel(0x8068_C080usize), this as u32);
        write_u32(this + 0x4A0, result_7);
    }
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8068B810` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_8068b810(this: usize) -> u32 {
    let object_3f0 = read_u32(this + 0x3F0) as usize;
    let method = read_u32(object_3f0 + 0x14) as usize;
    call1(method, (this + 0x3F0) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8068B840` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8068b840() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8068B850` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8068b850() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8068CB30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8068cb30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8068CD60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8068cd60() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8068CF20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8068cf20() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8068D050` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8068d050() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8068D320` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8068d320() {
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x8068D3E0` (`d_basesNP`), 84 bytes.
pub unsafe fn copy_into_e8_8068d3e0(this: usize) -> f32 {
    let field_e8 = read_f32(this + 0xE8);
    let global = read_f32(platform::rel(0x807C_9AFCusize));
    if field_e8.abs() < global {
        write_f32(this + 0xE8, global);
    }
    let field_e8_2 = read_f32(this + 0xE8);
    let field_484 = read_u32(this + 0x484);
    let global_2 = read_f32(platform::rel(0x807C_9B8Cusize));
    write_f32(this + 0xEC, global_2);
    let field_7f836440 = read_f32(((field_484 << 2).wrapping_add(platform::rel(0x807C_9BC0u32))) as usize);
    write_f32(this + 0xE8, (f64::from(field_7f836440) * f64::from(field_e8_2.abs())) as f32);
    field_e8_2.abs()
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8068D440` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8068d440() {
}

/// Calls the virtual method in slot `+0x98`.
///
/// # Original (untabled)
/// - Address: `0x8068D4E0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_98_8068d4e0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_9BC8usize));
    write_f32(this + 0x11C, global);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x98) as usize;
    let result = call1(method, this as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8068D500` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8068d500() {
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8068D570` (`d_basesNP`), 244 bytes.
pub unsafe fn step_through_8016d4b0_8068d570(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x5E4) as u32) != 0 {
            if ((this + 0x5E4) as u32) != 0 {
                write_u32(this + 0x5E4, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x5E4) as u32, 0x8032_9958);
                if ((this + 0x5E4) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x5E4) as u32, 0);
                }
            }
        }
        if ((this + 0x4AC) as u32) != 0 {
            if ((this + 0x4AC) as u32) != 0 {
                write_u32(this + 0x4AC, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x4AC) as u32, 0x8032_9958);
                if ((this + 0x4AC) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x4AC) as u32, 0);
                }
            }
        }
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

/// Runs 16 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8068D670` (`d_basesNP`), 1576 bytes.
pub unsafe fn step_through_8015f7c0_8068d670() -> u32 {
    // The original's frame of 0x140 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 78]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_F1B0usize));
    let global_2 = read_u32(platform::rel(0x807E_F1B4usize));
    let global_3 = read_u32(platform::rel(0x807E_F1B8usize));
    let global_4 = read_u32(platform::rel(0x807E_F1BCusize));
    let global_5 = read_u32(platform::rel(0x807E_F1C0usize));
    let global_6 = read_u32(platform::rel(0x807E_F1C4usize));
    let global_7 = read_u32(platform::rel(0x807E_F1C8usize));
    let global_8 = read_u32(platform::rel(0x807E_F1CCusize));
    let global_9 = read_u32(platform::rel(0x807E_F1D0usize));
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
    method_call(platform::rel(0x8082_AC30u32), platform::rel(0x807E_F2D0u32), platform::rel(0x807E_F1C8u32), global_8, global_7, global_6, global_5, global_4);
    let local_11c = read_u32(stack + 0x114);
    let local_120 = read_u32(stack + 0x118);
    let local_124 = read_u32(stack + 0x11C);
    let local_110 = read_u32(stack + 0x108);
    let local_114 = read_u32(stack + 0x10C);
    let local_118 = read_u32(stack + 0x110);
    let local_104 = read_u32(stack + 0xFC);
    let local_108 = read_u32(stack + 0x100);
    let local_10c = read_u32(stack + 0x104);
    write_u32(platform::rel(0x8082_AC30usize), platform::rel(0x807E_F3C8u32));
    write_u32(platform::rel(0x8082_AC3Cusize), local_11c);
    write_u32(platform::rel(0x8082_AC40usize), local_120);
    write_u32(platform::rel(0x8082_AC44usize), local_124);
    write_u32(platform::rel(0x8082_AC48usize), local_110);
    write_u32(platform::rel(0x8082_AC4Cusize), local_114);
    write_u32(platform::rel(0x8082_AC50usize), local_118);
    write_u32(platform::rel(0x8082_AC54usize), local_104);
    write_u32(platform::rel(0x8082_AC58usize), local_108);
    write_u32(platform::rel(0x8082_AC5Cusize), local_10c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_AC30u32), platform::rel(0x8068_DCA0u32), platform::rel(0x8082_AC20u32), local_108, local_104, local_118, local_114, local_110);
    let global_10 = read_u32(platform::rel(0x807E_F1D4usize));
    let global_11 = read_u32(platform::rel(0x807E_F1D8usize));
    let global_12 = read_u32(platform::rel(0x807E_F1DCusize));
    let global_13 = read_u32(platform::rel(0x807E_F1E0usize));
    let global_14 = read_u32(platform::rel(0x807E_F1E4usize));
    let global_15 = read_u32(platform::rel(0x807E_F1E8usize));
    let global_16 = read_u32(platform::rel(0x807E_F1ECusize));
    let global_17 = read_u32(platform::rel(0x807E_F1F0usize));
    let global_18 = read_u32(platform::rel(0x807E_F1F4usize));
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
    method_call(platform::rel(0x8082_AC70u32), platform::rel(0x807E_F2ECu32), platform::rel(0x807E_F1ECu32), global_17, global_16, global_15, global_14, global_13);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x8082_AC70usize), platform::rel(0x807E_F3C8u32));
    write_u32(platform::rel(0x8082_AC7Cusize), local_f8);
    write_u32(platform::rel(0x8082_AC80usize), local_fc);
    write_u32(platform::rel(0x8082_AC84usize), local_100);
    write_u32(platform::rel(0x8082_AC88usize), local_ec);
    write_u32(platform::rel(0x8082_AC8Cusize), local_f0);
    write_u32(platform::rel(0x8082_AC90usize), local_f4);
    write_u32(platform::rel(0x8082_AC94usize), local_e0);
    write_u32(platform::rel(0x8082_AC98usize), local_e4);
    write_u32(platform::rel(0x8082_AC9Cusize), local_e8);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_AC70u32), platform::rel(0x8068_DCA0u32), platform::rel(0x8082_AC60u32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_19 = read_u32(platform::rel(0x807E_F1F8usize));
    let global_20 = read_u32(platform::rel(0x807E_F1FCusize));
    let global_21 = read_u32(platform::rel(0x807E_F200usize));
    let global_22 = read_u32(platform::rel(0x807E_F204usize));
    let global_23 = read_u32(platform::rel(0x807E_F208usize));
    let global_24 = read_u32(platform::rel(0x807E_F20Cusize));
    let global_25 = read_u32(platform::rel(0x807E_F210usize));
    let global_26 = read_u32(platform::rel(0x807E_F214usize));
    let global_27 = read_u32(platform::rel(0x807E_F218usize));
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
    method_call(platform::rel(0x8082_ACB0u32), platform::rel(0x807E_F308u32), platform::rel(0x807E_F210u32), global_26, global_25, global_24, global_23, global_22);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x8082_ACB0usize), platform::rel(0x807E_F3C8u32));
    write_u32(platform::rel(0x8082_ACBCusize), local_d4);
    write_u32(platform::rel(0x8082_ACC0usize), local_d8);
    write_u32(platform::rel(0x8082_ACC4usize), local_dc);
    write_u32(platform::rel(0x8082_ACC8usize), local_c8);
    write_u32(platform::rel(0x8082_ACCCusize), local_cc);
    write_u32(platform::rel(0x8082_ACD0usize), local_d0);
    write_u32(platform::rel(0x8082_ACD4usize), local_bc);
    write_u32(platform::rel(0x8082_ACD8usize), local_c0);
    write_u32(platform::rel(0x8082_ACDCusize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_ACB0u32), platform::rel(0x8068_DCA0u32), platform::rel(0x8082_ACA0u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_28 = read_u32(platform::rel(0x807E_F21Cusize));
    let global_29 = read_u32(platform::rel(0x807E_F220usize));
    let global_30 = read_u32(platform::rel(0x807E_F224usize));
    let global_31 = read_u32(platform::rel(0x807E_F228usize));
    let global_32 = read_u32(platform::rel(0x807E_F22Cusize));
    let global_33 = read_u32(platform::rel(0x807E_F230usize));
    let global_34 = read_u32(platform::rel(0x807E_F234usize));
    let global_35 = read_u32(platform::rel(0x807E_F238usize));
    let global_36 = read_u32(platform::rel(0x807E_F23Cusize));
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
    method_call(platform::rel(0x8082_ACF0u32), platform::rel(0x807E_F324u32), platform::rel(0x807E_F234u32), global_35, global_34, global_33, global_32, global_31);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x8082_ACF0usize), platform::rel(0x807E_F3C8u32));
    write_u32(platform::rel(0x8082_ACFCusize), local_b0);
    write_u32(platform::rel(0x8082_AD00usize), local_b4);
    write_u32(platform::rel(0x8082_AD04usize), local_b8);
    write_u32(platform::rel(0x8082_AD08usize), local_a4);
    write_u32(platform::rel(0x8082_AD0Cusize), local_a8);
    write_u32(platform::rel(0x8082_AD10usize), local_ac);
    write_u32(platform::rel(0x8082_AD14usize), local_98);
    write_u32(platform::rel(0x8082_AD18usize), local_9c);
    write_u32(platform::rel(0x8082_AD1Cusize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_ACF0u32), platform::rel(0x8068_DCA0u32), platform::rel(0x8082_ACE0u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_37 = read_u32(platform::rel(0x807E_F240usize));
    let global_38 = read_u32(platform::rel(0x807E_F244usize));
    let global_39 = read_u32(platform::rel(0x807E_F248usize));
    let global_40 = read_u32(platform::rel(0x807E_F24Cusize));
    let global_41 = read_u32(platform::rel(0x807E_F250usize));
    let global_42 = read_u32(platform::rel(0x807E_F254usize));
    let global_43 = read_u32(platform::rel(0x807E_F258usize));
    let global_44 = read_u32(platform::rel(0x807E_F25Cusize));
    let global_45 = read_u32(platform::rel(0x807E_F260usize));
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
    method_call(platform::rel(0x8082_AD30u32), platform::rel(0x807E_F348u32), platform::rel(0x807E_F258u32), global_44, global_43, global_42, global_41, global_40);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_AD30usize), platform::rel(0x807E_F3C8u32));
    write_u32(platform::rel(0x8082_AD3Cusize), local_8c);
    write_u32(platform::rel(0x8082_AD40usize), local_90);
    write_u32(platform::rel(0x8082_AD44usize), local_94);
    write_u32(platform::rel(0x8082_AD48usize), local_80);
    write_u32(platform::rel(0x8082_AD4Cusize), local_84);
    write_u32(platform::rel(0x8082_AD50usize), local_88);
    write_u32(platform::rel(0x8082_AD54usize), local_74);
    write_u32(platform::rel(0x8082_AD58usize), local_78);
    write_u32(platform::rel(0x8082_AD5Cusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_AD30u32), platform::rel(0x8068_DCA0u32), platform::rel(0x8082_AD20u32), local_78, local_74, local_88, local_84, local_80);
    let global_46 = read_u32(platform::rel(0x807E_F264usize));
    let global_47 = read_u32(platform::rel(0x807E_F268usize));
    let global_48 = read_u32(platform::rel(0x807E_F26Cusize));
    let global_49 = read_u32(platform::rel(0x807E_F270usize));
    let global_50 = read_u32(platform::rel(0x807E_F274usize));
    let global_51 = read_u32(platform::rel(0x807E_F278usize));
    let global_52 = read_u32(platform::rel(0x807E_F27Cusize));
    let global_53 = read_u32(platform::rel(0x807E_F280usize));
    let global_54 = read_u32(platform::rel(0x807E_F284usize));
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
    method_call(platform::rel(0x8082_AD70u32), platform::rel(0x807E_F36Cu32), platform::rel(0x807E_F27Cu32), global_53, global_52, global_51, global_50, global_49);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_AD70usize), platform::rel(0x807E_F3C8u32));
    write_u32(platform::rel(0x8082_AD7Cusize), local_68);
    write_u32(platform::rel(0x8082_AD80usize), local_6c);
    write_u32(platform::rel(0x8082_AD84usize), local_70);
    write_u32(platform::rel(0x8082_AD88usize), local_5c);
    write_u32(platform::rel(0x8082_AD8Cusize), local_60);
    write_u32(platform::rel(0x8082_AD90usize), local_64);
    write_u32(platform::rel(0x8082_AD94usize), local_50);
    write_u32(platform::rel(0x8082_AD98usize), local_54);
    write_u32(platform::rel(0x8082_AD9Cusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_AD70u32), platform::rel(0x8068_DCA0u32), platform::rel(0x8082_AD60u32), local_54, local_50, local_64, local_60, local_5c);
    let global_55 = read_u32(platform::rel(0x807E_F288usize));
    let global_56 = read_u32(platform::rel(0x807E_F28Cusize));
    let global_57 = read_u32(platform::rel(0x807E_F290usize));
    let global_58 = read_u32(platform::rel(0x807E_F294usize));
    let global_59 = read_u32(platform::rel(0x807E_F298usize));
    let global_60 = read_u32(platform::rel(0x807E_F29Cusize));
    let global_61 = read_u32(platform::rel(0x807E_F2A0usize));
    let global_62 = read_u32(platform::rel(0x807E_F2A4usize));
    let global_63 = read_u32(platform::rel(0x807E_F2A8usize));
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
    method_call(platform::rel(0x8082_ADB0u32), platform::rel(0x807E_F388u32), platform::rel(0x807E_F2A0u32), global_62, global_61, global_60, global_59, global_58);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_ADB0usize), platform::rel(0x807E_F3C8u32));
    write_u32(platform::rel(0x8082_ADBCusize), local_44);
    write_u32(platform::rel(0x8082_ADC0usize), local_48);
    write_u32(platform::rel(0x8082_ADC4usize), local_4c);
    write_u32(platform::rel(0x8082_ADC8usize), local_38);
    write_u32(platform::rel(0x8082_ADCCusize), local_3c);
    write_u32(platform::rel(0x8082_ADD0usize), local_40);
    write_u32(platform::rel(0x8082_ADD4usize), local_2c);
    write_u32(platform::rel(0x8082_ADD8usize), local_30);
    write_u32(platform::rel(0x8082_ADDCusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_ADB0u32), platform::rel(0x8068_DCA0u32), platform::rel(0x8082_ADA0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_64 = read_u32(platform::rel(0x807E_F2ACusize));
    let global_65 = read_u32(platform::rel(0x807E_F2B0usize));
    let global_66 = read_u32(platform::rel(0x807E_F2B4usize));
    let global_67 = read_u32(platform::rel(0x807E_F2B8usize));
    let global_68 = read_u32(platform::rel(0x807E_F2BCusize));
    let global_69 = read_u32(platform::rel(0x807E_F2C0usize));
    let global_70 = read_u32(platform::rel(0x807E_F2C4usize));
    let global_71 = read_u32(platform::rel(0x807E_F2C8usize));
    let global_72 = read_u32(platform::rel(0x807E_F2CCusize));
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
    method_call(platform::rel(0x8082_ADF0u32), platform::rel(0x807E_F3A8u32), platform::rel(0x807E_F2C4u32), global_71, global_70, global_69, global_68, global_67);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_ADF0usize), platform::rel(0x807E_F3C8u32));
    write_u32(platform::rel(0x8082_ADFCusize), local_20);
    write_u32(platform::rel(0x8082_AE00usize), local_24);
    write_u32(platform::rel(0x8082_AE04usize), local_28);
    write_u32(platform::rel(0x8082_AE08usize), local_14);
    write_u32(platform::rel(0x8082_AE0Cusize), local_18);
    write_u32(platform::rel(0x8082_AE10usize), local_1c);
    write_u32(platform::rel(0x8082_AE14usize), global_64);
    write_u32(platform::rel(0x8082_AE18usize), local_c);
    write_u32(platform::rel(0x8082_AE1Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_16 = method_call(platform::rel(0x8082_ADF0u32), platform::rel(0x8068_DCA0u32), platform::rel(0x8082_ADE0u32), local_c, global_64, local_1c, local_18, local_14);
    result_16
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8068DD00` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8068dd00(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8068DD90` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8068dd90(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x8068E810`.
///
/// # Original (untabled)
/// - Address: `0x8068DEB0` (`d_basesNP`), 64 bytes.
pub unsafe fn forward_to_8068e810_8068deb0(arg3: u32, arg4: u32, arg5: u32) -> u32 {
    let result = call5(platform::rel(0x8068_E810usize), 8, arg3, arg4, arg5, arg3);
    result
}

/// Calls `0x8068E790`.
///
/// # Original (untabled)
/// - Address: `0x8068DED0` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_8068e790_8068ded0(arg3: u32, arg4: u32) -> u32 {
    let result = call3(platform::rel(0x8068_E790usize), 8, arg3, arg4);
    result
}

/// Calls `0x8068E710`.
///
/// # Original (untabled)
/// - Address: `0x8068DEE0` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_8068e710_8068dee0(arg3: u32, arg4: u32) -> u32 {
    let result = call3(platform::rel(0x8068_E710usize), 8, arg3, arg4);
    result
}

/// Calls `0x8068E810`.
///
/// # Original (untabled)
/// - Address: `0x8068DEF0` (`d_basesNP`), 64 bytes.
pub unsafe fn forward_to_8068e810_8068def0(arg3: u32, arg4: u32, arg5: u32) -> u32 {
    let result = call5(platform::rel(0x8068_E810usize), 7, arg3, arg4, arg5, arg3);
    result
}

/// Calls `0x8068E790`.
///
/// # Original (untabled)
/// - Address: `0x8068DF10` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_8068e790_8068df10(arg3: u32, arg4: u32) -> u32 {
    let result = call3(platform::rel(0x8068_E790usize), 7, arg3, arg4);
    result
}

/// Calls `0x8068E710`.
///
/// # Original (untabled)
/// - Address: `0x8068DF20` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_8068e710_8068df20(arg3: u32, arg4: u32) -> u32 {
    let result = call3(platform::rel(0x8068_E710usize), 7, arg3, arg4);
    result
}

/// Calls `0x8068E810`.
///
/// # Original (untabled)
/// - Address: `0x8068DF30` (`d_basesNP`), 64 bytes.
pub unsafe fn forward_to_8068e810_8068df30(arg3: u32, arg4: u32, arg5: u32) -> u32 {
    let result = call5(platform::rel(0x8068_E810usize), 6, arg3, arg4, arg5, arg3);
    result
}

/// Calls `0x8068E790`.
///
/// # Original (untabled)
/// - Address: `0x8068DF50` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_8068e790_8068df50(arg3: u32, arg4: u32) -> u32 {
    let result = call3(platform::rel(0x8068_E790usize), 6, arg3, arg4);
    result
}

/// Calls `0x8068E710`.
///
/// # Original (untabled)
/// - Address: `0x8068DF60` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_8068e710_8068df60(arg3: u32, arg4: u32) -> u32 {
    let result = call3(platform::rel(0x8068_E710usize), 6, arg3, arg4);
    result
}

/// Calls `0x8068E810`.
///
/// # Original (untabled)
/// - Address: `0x8068DF70` (`d_basesNP`), 64 bytes.
pub unsafe fn forward_to_8068e810_8068df70(arg3: u32, arg4: u32, arg5: u32) -> u32 {
    let result = call5(platform::rel(0x8068_E810usize), 5, arg3, arg4, arg5, arg3);
    result
}
