//! `daObjLudwig_c`: 21 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{RecDaObjLudwigCurvePtr, RecDaObjLudwigUnk5ec, RecDaObjLudwigUnk5f4, RecDaObjLudwigUnk6c0, RecDaObjLudwigUnk6c8};
use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DaObjLudwig};
use crate::game::bases::*;


/// Loads `g3d/lift_boss_ludwig.brres` and its magic pane.
///
/// # Original
/// `FUN_807146F0`, `0x807146F0`, 312 bytes,
/// `work/ghidra/rel-d_basesNP/export/807146f0_FUN_807146f0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - Ludwig lift object; accessor `+0x524`, resource `+0x540`, model
///   `+0x544`, magic `+0x550`, binding `+0x554`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the BRRES, binds `lift_boss_ludwig` at priority `0x120`, attaches
/// `magic_lift_boss_ludwig`, starts it at `0x807CCC48` and releases the
/// accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the three names and every call are explicit.
pub unsafe fn load_lift_model_807146f0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaObjLudwig::OFFSET_ALLOCATOR_524,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_71A0u32),
        crate::platform::rel(0x8080_7184u32)
    );
    DaObjLudwig::at(actor).set_res_file(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaObjLudwig::OFFSET_RES_FILE, crate::platform::rel(0x8080_71A0u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_A3A0,
        actor + DaObjLudwig::OFFSET_MODEL,
        model_binding.as_mut_ptr() as u32,
        actor + DaObjLudwig::OFFSET_ALLOCATOR_524,
        0x120,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaObjLudwig::OFFSET_MODEL);

    let magic = abi_call2!(0x8023_A270, actor + DaObjLudwig::OFFSET_RES_FILE, crate::platform::rel(0x8080_71B4u32));
    DaObjLudwig::at(actor).set_unk_550(magic);
    let mut magic_model = crate::platform::GuestLocal::new( [model]);
    let mut magic_source = crate::platform::GuestLocal::new( [magic]);
    abi_call6!(
        0x8016_7420,
        actor + DaObjLudwig::OFFSET_TEX_SRT_ANIM,
        magic_model.as_mut_ptr() as u32,
        magic_source.as_mut_ptr() as u32,
        actor + DaObjLudwig::OFFSET_ALLOCATOR_524,
        0,
        1
    );
    let mut magic_slot = crate::platform::GuestLocal::new( [DaObjLudwig::at(actor).unk_550()]);
    abi_call5!(
        0x8016_7800,
        actor + DaObjLudwig::OFFSET_TEX_SRT_ANIM,
        actor + DaObjLudwig::OFFSET_MODEL,
        magic_slot.as_mut_ptr() as u32,
        0,
        0
    );
    vmethod1(actor + DaObjLudwig::OFFSET_MODEL, 0x18, (actor + DaObjLudwig::OFFSET_TEX_SRT_ANIM) as u32);
    call_f32_u32x2(
        0x8016_7B40,
        platform::read_f32(crate::platform::rel(0x807C_CC48)),
        (actor + DaObjLudwig::OFFSET_TEX_SRT_ANIM) as u32,
        0,
    );
    abi_call1!(0x8006_90E0, actor + DaObjLudwig::OFFSET_ALLOCATOR_524);
}

/// Constructs the `0x890`-byte Ludwig lift object.
///
/// # Original
/// - Ghidra: `FUN_807144C0` at `0x807144c0` (384 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807144c0_FUN_807144c0.c`
///
/// # Arguments
/// * `actor` - storage for the whole object.
///
/// # Returns
/// `actor`, matching the C's `return param_1`.
///
/// # Side effects
/// Writes the class vtable `0x808071E0` at `+0x60`, initialises the resource
/// accessor `+0x524`, the model holder `+0x544`, the two animation blocks at
/// `+0x560` and `+0x584`, and builds four 0x28/0x18-byte controller arrays
/// through `0x802DC9A0` (bodies `0x80672B90`/`0x80672BE0` at `+0x600`,
/// `0x80685B50`/`0x80685BA0` at `+0x6D4`). The two inline object chains start
/// at `+0x5E4` (`0x807EA5B0`) and `+0x6B8` (`0x807EDF98`), each with a
/// self-referencing sentinel at `+0x5EC`/`+0x6C0` and `+0x5F4`/`+0x6C8`. The
/// object ends at `+0x760` (vtable `0x80310ED8`) with the timer `+0x888`.
///
/// # Safety
/// `actor` must point to `0x890` writable bytes and the NW4R helpers must be
/// usable.
///
/// # Confidence
/// high - every vtable, offset, count and helper call is literal; the class
/// name is `// inferred:` from the `lift_boss_ludwig` loader [`load_lift_model_807146f0`].
pub unsafe fn da_obj_ludwig_da_obj_ludwig_c(actor: usize) -> usize {
    platform::call1(0x8009_4E80, actor as u32);
    platform::write_u32(actor + DActor::OFFSET_VPTR, crate::platform::rel(0x8080_71E0));
    abi_call1!(0x8006_9020, actor + DaObjLudwig::OFFSET_ALLOCATOR_524);
    DaObjLudwig::at(actor).set_res_file(0);
    abi_call1!(0x8016_A2F0, actor + DaObjLudwig::OFFSET_MODEL);
    DaObjLudwig::at(actor).set_unk_550(0);
    DaObjLudwig::at(actor).set_tex_srt_anim(0x8032_95D8);
    DaObjLudwig::at(actor).set_unk_558(0);
    DaObjLudwig::at(actor).set_unk_55c(0);
    abi_call1!(0x8016_A5E0, actor + DaObjLudwig::OFFSET_ALLOCATOR_560);
    DaObjLudwig::at(actor).set_unk_57c(0);
    DaObjLudwig::at(actor).set_tex_srt_anim(0x8032_9578);
    abi_call1!(0x800D_B130, actor + DaObjLudwig::OFFSET_UNK_584);
    DaObjLudwig::at(actor).set_unk_5f0(0x8035_0068);
    DaObjLudwig::at(actor).set_unk_5ec((actor + DaObjLudwig::OFFSET_UNK_5F0) as u32);
    DaObjLudwig::at(actor).set_unk_5e8(0);
    DaObjLudwig::at(actor).set_unk_5f4((actor + DaObjLudwig::OFFSET_UNK_5E4) as u32);
    DaObjLudwig::at(actor).set_unk_5f8(0);
    DaObjLudwig::at(actor).set_unk_5fc(0);
    DaObjLudwig::at(actor).set_unk_5e4(crate::platform::rel(0x807E_A5B0));
    abi_call5!(
        0x802D_C9A0,
        actor + DaObjLudwig::OFFSET_UNK_600,
        crate::platform::rel(0x8067_2B90u32),
        crate::platform::rel(0x8067_2BE0u32),
        0x28,
        4
    );
    abi_call1!(0x800E_8130, actor + DaObjLudwig::OFFSET_UNK_6A0);
    DaObjLudwig::at(actor).set_unk_6c4(0x8035_0068);
    DaObjLudwig::at(actor).set_unk_6c0((actor + DaObjLudwig::OFFSET_UNK_6C4) as u32);
    DaObjLudwig::at(actor).set_unk_6bc(0);
    DaObjLudwig::at(actor).set_unk_6c8((actor + DaObjLudwig::OFFSET_UNK_6B8) as u32);
    DaObjLudwig::at(actor).set_unk_6cc(0);
    DaObjLudwig::at(actor).set_unk_6d0(0);
    DaObjLudwig::at(actor).set_unk_6b8(crate::platform::rel(0x807E_DF98));
    abi_call5!(
        0x802D_C9A0,
        actor + DaObjLudwig::OFFSET_UNK_6D4,
        crate::platform::rel(0x8068_5B50u32),
        crate::platform::rel(0x8068_5BA0u32),
        0x18,
        4
    );
    abi_call1!(0x800E_8130, actor + DaObjLudwig::OFFSET_UNK_734);
    abi_call1!(0x802D_7AA0, actor + DaObjLudwig::OFFSET_EFFECT);
    DaObjLudwig::at(actor).set_unk_874(0);
    DaObjLudwig::at(actor).set_unk_878(0);
    DaObjLudwig::at(actor).set_unk_87c(0);
    DaObjLudwig::at(actor).set_unk_87d(0);
    DaObjLudwig::at(actor).set_unk_880(0);
    DaObjLudwig::at(actor).set_unk_884(0);
    DaObjLudwig::at(actor).set_effect(0x8031_0ED8);
    DaObjLudwig::at(actor).set_timer(0);
    actor
}

/// Returns the product of the two global floats at `0x807CCC40` and
/// `0x807CCC14`.
///
/// # Original
/// - Ghidra: `FUN_80714640` at `0x80714640` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80714640_FUN_80714640.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x807CCC40 * 0x807CCC14` as `f32`.
///
/// # Side effects
/// None; read-only.
///
/// # Safety
/// Both constants must be readable; they live in the REL's read-only data.
///
/// # Confidence
/// high - the two loads and the multiply are literal; the role of the product
/// is `// unknown:`.
pub unsafe fn get_product_of_globals_807ccc40_807ccc14_80714640() -> f32 {
    platform::read_f32(crate::platform::rel(0x807C_CC40)) * platform::read_f32(crate::platform::rel(0x807C_CC14))
}

/// Ages the lift timer and ticks the interface and animation objects.
///
/// # Original
/// - Ghidra: `FUN_80714A60` at `0x80714a60` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80714a60_FUN_80714a60.c`
///
/// # Arguments
/// * `actor` - live lift object; timer `+0x888`, interface `+0x394`,
///   animation object `+0x584`.
///
/// # Returns
/// `1`, matching the C.
///
/// # Side effects
/// Decrements the halfword at `+0x888` while non-zero, runs virtual `+0x10` on
/// the interface at `+0x394` and virtual `+0x0C` on the object at `+0x584`.
///
/// # Safety
/// Both inline objects must be initialised and their vtables valid.
///
/// # Confidence
/// high - the guarded decrement and both virtual slots are literal.
pub unsafe fn age_lift_timer_80714a60(actor: usize) -> u32 {
    let timer = DaObjLudwig::at(actor).timer();
    if timer != 0 {
        DaObjLudwig::at(actor).set_timer(timer - 1);
    }
    vmethod0(actor + DActorMultiState::OFFSET_STATE_MGR, 0x10);
    vmethod0(actor + DaObjLudwig::OFFSET_UNK_584, 0x0C);
    1
}

/// Rebuilds the lift matrix from the position, the `+0x104` angle and a
/// uniform scale.
///
/// # Original
/// - Ghidra: `FUN_80714B20` at `0x80714b20` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80714b20_FUN_80714b20.c`
///
/// # Arguments
/// * `actor` - live lift object; position `+0xAC..+0xB4`, matrix `+0x7C`,
///   angle `+0x104`, model holder `+0x544`, root `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801C0BD0` (build matrix), `0x8016EEF0` (Z angle), a second
/// `0x801C0BD0` for the `0x807CCC50` scale matrix, `0x801C0540` (multiply),
/// then `0x8016A170`/`0x8016A150` to bind the matrix and scale.
///
/// # Safety
/// `actor` must be live and its model holder constructed.
///
/// # Confidence
/// high - every call, offset and constant is literal; the `(double)` casts are
/// the decompiler's missing prototypes for single-precision arguments.
pub unsafe fn rebuild_lift_matrix_80714b20(actor: usize) {
    call_f32x3_u32(
        0x801C_0BD0,
        DBaseActor::at(actor as usize).pos().x(),
        DBaseActor::at(actor as usize).pos().y(),
        DBaseActor::at(actor as usize).pos().z(),
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );
    let mut angle_z = crate::platform::GuestLocal::new( [(DBaseActor::at(actor as usize).angle().z() as u16)]);
    abi_call2!(0x8016_EEF0, actor + DBaseActor::OFFSET_MATRIX, angle_z.as_mut_ptr() as u32);
    let scale = platform::read_f32(crate::platform::rel(0x807C_CC50));
    let mut scale_matrix = crate::platform::GuestLocal::new( [0u32; 13]);
    call_f32x3_u32(
        0x801C_0BD0,
        scale,
        scale,
        scale,
        scale_matrix.as_mut_ptr() as u32,
    );
    abi_call3!(
        0x801C_0540,
        actor + DBaseActor::OFFSET_MATRIX,
        scale_matrix.as_mut_ptr() as u32,
        actor + DBaseActor::OFFSET_MATRIX
    );
    abi_call2!(0x8016_A170, actor + DaObjLudwig::OFFSET_MODEL, actor + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, actor + DaObjLudwig::OFFSET_MODEL, actor + DBaseActor::OFFSET_SCALE);
}

/// Folds the lift curve value back between its two bounds.
///
/// # Original
/// - Ghidra: `FUN_80714C90` at `0x80714c90` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80714c90_FUN_80714c90.c`
///
/// # Arguments
/// * `actor` - live lift object; upper bound `+0x6A8`, lower bound `+0x6A4`,
///   curve pointer `+0x74C`, curve scale `+0x750`.
///
/// # Returns
/// The curve value at `curve[0] + scale * curve[3]`, mirrored once around the
/// upper bound when it exceeds it and once around the lower bound when it drops
/// below it.
///
/// # Side effects
/// None; read-only.
///
/// # Safety
/// `+0x74C` must point to at least four readable floats.
///
/// # Confidence
/// medium - the arithmetic is literal, but the two field roles are `// inferred:`
/// from the driver [`drive_lift_along_curve_80714d40`].
pub unsafe fn fold_curve_value_80714c90(actor: usize) -> f32 {
    let upper = DaObjLudwig::at(actor).upper_limit();
    let lower = DaObjLudwig::at(actor).lower_limit();
    let curve = DaObjLudwig::at(actor).curve_ptr() as usize;
    let mut value = RecDaObjLudwigCurvePtr::at(curve).unk_0()
        + DaObjLudwig::at(actor).curve_weight() * RecDaObjLudwigCurvePtr::at(curve).unk_c();
    if upper <= value {
        value = upper - (value - upper);
    }
    if value <= lower {
        value = lower - (value - lower);
    }
    value
}

/// Sets the lift's "moving up" latch at `+0x754`.
///
/// # Original
/// - Ghidra: `FUN_80714CE0` at `0x80714ce0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80714ce0_FUN_80714ce0.c`
///
/// # Arguments
/// * `actor` - live lift object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes byte `1` at `+0x754`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - single literal store; the latch name is `// inferred:` from its use in
/// [`drive_lift_along_curve_80714d40`].
pub unsafe fn set_unk_754_80714ce0(actor: usize) {
    DaObjLudwig::at(actor).set_unk_754(1);
}

/// Clears the lift's "moving up" latch at `+0x754`.
///
/// # Original
/// - Ghidra: `FUN_80714CF0` at `0x80714cf0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80714cf0_FUN_80714cf0.c`
///
/// # Arguments
/// * `actor` - live lift object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes byte `0` at `+0x754`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - single literal store; the latch name is `// inferred:` from its use in
/// [`drive_lift_along_curve_80714d40`].
pub unsafe fn set_unk_754_80714cf0(actor: usize) {
    DaObjLudwig::at(actor).set_unk_754(0);
}

/// Initialises the lift curve driver fields.
///
/// # Original
/// - Ghidra: `FUN_80714D00` at `0x80714d00` (52 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80714d00_FUN_80714d00.c`
///
/// # Arguments
/// * `actor` - live lift object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears the byte at `+0x580`, points `+0x74C` at the curve block `+0x6A0`,
/// writes the zero constant `0x807CCC50` at `+0x750` and `+0x758`, clears the
/// latch `+0x754` and writes the constant `0x807CCC48` at `+0x75C`.
///
/// # Safety
/// `actor` must be live through `+0x75C`.
///
/// # Confidence
/// high - every offset and constant is literal; the field roles are
/// `// inferred:` from [`drive_lift_along_curve_80714d40`].
pub unsafe fn init_lift_curve_driver_80714d00(actor: usize) {
    let zero = platform::read_u32(crate::platform::rel(0x807C_CC50));
    let one = platform::read_u32(crate::platform::rel(0x807C_CC48));
    DaObjLudwig::at(actor).set_unk_580(0);
    DaObjLudwig::at(actor).set_curve_ptr((actor + DaObjLudwig::OFFSET_UNK_6A0) as u32);
    DaObjLudwig::at(actor).set_curve_weight(f32::from_bits(zero));
    DaObjLudwig::at(actor).set_unk_754(0);
    DaObjLudwig::at(actor).set_base_y(f32::from_bits(zero));
    DaObjLudwig::at(actor).set_amplitude(f32::from_bits(one));
}

/// Drives the lift along its curve and latches the end of the travel.
///
/// # Original
/// - Ghidra: `FUN_80714D40` at `0x80714d40` (356 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80714d40_FUN_80714d40.c`
///
/// # Arguments
/// * `actor` - live lift object; curve block `+0x6A0`, curve target from
///   [`fold_curve_value_80714c90`], latch `+0x754`, speed fields `+0x6AC`/`+0x740`, base
///   `+0x758`, rate `+0x75C`, animation block `+0x5E4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances `0x800E81E0` on the curve block, compares the curve value with its
/// target and either shrinks (latch set) or restores (latch clear) the two rate
/// fields by `0x807CCC74`, samples `0x800E8770` into a four-float scratch block
/// and rewrites the height `+0xB0` from the second sample, clearing `+0xE8`,
/// `+0xEC` and `+0xF0`.
///
/// # Safety
/// `actor` must be live and `0x800E8770` must accept
/// `(f32, f32 *out, anim *)`.
///
/// # Confidence
/// medium - every offset and branch is literal, but the export also carries the
/// paired-single `GQR0` artefact (`ldexpf` prologue/epilogue), which has no Rust
/// equivalent and is documented rather than modelled.
pub unsafe fn drive_lift_along_curve_80714d40(actor: usize) {
    // observed: the C's ldexpf(GQR0) prologue/epilogue is the paired-single
    // quantiser register, not part of the algorithm.
    abi_call1!(0x800E_81E0, actor + DaObjLudwig::OFFSET_UNK_6A0);
    let target = fold_curve_value_80714c90(actor);
    let error = (DaObjLudwig::at(actor).unk_6a0() - target).abs();
    let threshold = platform::read_f32(crate::platform::rel(0x807C_CC48));
    if DaObjLudwig::at(actor).unk_754() == 0 {
        if threshold < error {
            set_unk_754_80714ce0(actor);
            let shrink = platform::read_f32(crate::platform::rel(0x807C_CC74));
            let rate = shrink * DaObjLudwig::at(actor).unk_740();
            DaObjLudwig::at(actor).set_unk_6ac(shrink * DaObjLudwig::at(actor).unk_6ac());
            DaObjLudwig::at(actor).set_unk_740(rate);
        }
    } else if error < threshold {
        set_unk_754_80714cf0(actor);
        let low = platform::read_f32(crate::platform::rel(0x807C_CC70));
        let high = platform::read_f32(crate::platform::rel(0x807C_CC48));
        let vertical = if platform::read_f32(crate::platform::rel(0x807C_CC50)) < DaObjLudwig::at(actor).unk_6ac() {
            high
        } else {
            low
        };
        DaObjLudwig::at(actor).set_unk_6ac(vertical);
        let lateral = if platform::read_f32(crate::platform::rel(0x807C_CC50)) < DaObjLudwig::at(actor).unk_740() {
            high
        } else {
            low
        };
        DaObjLudwig::at(actor).set_unk_740(lateral);
    }
    let mut sample = crate::platform::GuestLocal::at_frame_unwritten(8, [0f32; 4]);
    call_f32_u32x2(
        0x800E_8770,
        DaObjLudwig::at(actor).unk_6a0(),
        sample.as_mut_ptr() as u32,
        (actor + DaObjLudwig::OFFSET_UNK_5E4) as u32,
    );
    let zero = platform::read_f32(crate::platform::rel(0x807C_CC50));
    DBaseActor::at(actor as usize).speed().set_x(zero);
    DBaseActor::at(actor as usize).speed().set_y(zero);
    DBaseActor::at(actor as usize).pos().set_y(DaObjLudwig::at(actor).base_y() + sample[1] * DaObjLudwig::at(actor).amplitude());
    DBaseActor::at(actor as usize).speed().set_z(zero);
}

/// Converts the `+0x734` animation frame into the `+0x104` rotation angle.
///
/// # Original
/// - Ghidra: `FUN_80714EB0` at `0x80714eb0` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80714eb0_FUN_80714eb0.c`
///
/// # Arguments
/// * `actor` - live lift object; animation block `+0x734`, curve cache `+0x6B8`,
///   rate `+0x75C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Steps `0x800E81E0` on `+0x734`, samples `0x800E85A0` and writes the scaled
/// truncated angle at `+0x104`.
///
/// # Safety
/// `actor` must be live and `0x800E85A0` must accept `(f64, ptr)`.
///
/// # Confidence
/// medium - the two call targets and every store are literal; the C's
/// `CONCAT44(0x43300000, x ^ 0x80000000) - DAT_807ccc78` is the signed-int to
/// double bit idiom, reproduced as plain casts, and the two global doubles are
/// `// inferred:` scale/offset constants.
pub unsafe fn convert_frame_to_angle_80714eb0(actor: usize) {
    abi_call1!(0x800E_81E0, actor + DaObjLudwig::OFFSET_UNK_734);
    let value = call_f64_u32(
        0x800E_85A0,
        DaObjLudwig::at(actor).unk_734() as f64,
        (actor + DaObjLudwig::OFFSET_UNK_6B8) as u32,
    );
    // observed: the CONCAT44 form is Ghidra's signed-int-to-double conversion.
    // observed: `lfs f0,-0x2324(r3)` (an f32 at 0x8042_DCDC) / `fmuls` / `fctiwz`.
    let step = ((value * platform::read_f32(0x8042_DCDC) as f64) as f32 as i32) as i16;
    let angle = (DaObjLudwig::at(actor).amplitude() * step as f32) as i32 as i16;
    DBaseActor::at(actor as usize).angle().set_z((angle as u16) as i16);
}

/// Spawns `Wm_lu_liftspark` at the lift position.
///
/// # Original
/// - Ghidra: `FUN_80714F40` at `0x80714f40` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80714f40_FUN_80714f40.c`
///
/// # Arguments
/// * `actor` - live lift object; effect owner `+0x760`, position `+0xAC..+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls virtual `+0xA0` on the effect owner at `+0x760` with the name
/// `Wm_lu_liftspark` (`0x808071D0`) and a three-float position whose Z is the
/// constant `0x807CCC80`.
///
/// # Safety
/// `+0x760` must hold a live effect manager with a valid vtable.
///
/// # Confidence
/// high - the slot, the name pointer and the argument order are literal.
pub unsafe fn spawn_lift_spark_80714f40(actor: usize) {
    let mut position = crate::platform::GuestLocal::at_frame(8, [
        DBaseActor::at(actor).pos().x().to_bits(),
        DBaseActor::at(actor).pos().y().to_bits(),
        platform::read_u32(crate::platform::rel(0x807C_CC80)),
    ]);
    let owner = actor + DaObjLudwig::OFFSET_EFFECT;
    let spawn = ptr_at(ptr_at(owner) + 0xA0);
    abi_call6!(
        spawn,
        owner,
        crate::platform::rel(0x8080_71D0u32),
        0,
        position.as_mut_ptr() as u32,
        0,
        0
    );
}

/// Binds the two lift animation tracks to the curve blocks.
///
/// # Original
/// - Ghidra: `FUN_80714FD0` at `0x80714fd0` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80714fd0_FUN_80714fd0.c`
///
/// # Arguments
/// * `actor` - live lift object; blocks `+0x6A0` and `+0x734`, track sources
///   `+0x5EC`/`+0x5F4` and `+0x6C0`/`+0x6C8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs `0x800E81B0` twice, mixing the two track floats at `+0x24` (first pair)
/// and `+0x14` (second pair) into the two blocks, using the constant
/// `0x807CCC48` as the blend rate; then writes `0x807CCC3C` at `+0xEC` and
/// `0x807CCC50` at `+0x114`.
///
/// # Safety
/// The four track pointers must be live and the two blocks writable.
///
/// # Confidence
/// medium - the sequence, the two mixes and the two stores are literal; the
/// meaning of the two per-track float fields is `// unknown:`.
pub unsafe fn da_obj_ludwig_initialize_state_battle_ready(actor: usize) {
    let rate = platform::read_f32(crate::platform::rel(0x807C_CC48));
    let vertical_first = DaObjLudwig::at(actor).unk_5ec() as usize;
    let vertical_second = DaObjLudwig::at(actor).unk_5f4() as usize;
    call_f32x3_u32x2(
        0x800E_81B0,
        rate,
        RecDaObjLudwigUnk5ec::at(vertical_first).unk_24(),
        RecDaObjLudwigUnk5f4::at(vertical_second).unk_24(),
        (actor + DaObjLudwig::OFFSET_UNK_6A0) as u32,
        2,
    );
    let lateral_first = DaObjLudwig::at(actor).unk_6c0() as usize;
    let lateral_second = DaObjLudwig::at(actor).unk_6c8() as usize;
    call_f32x3_u32x2(
        0x800E_81B0,
        rate,
        RecDaObjLudwigUnk6c0::at(lateral_first).unk_14(),
        RecDaObjLudwigUnk6c8::at(lateral_second).unk_14(),
        (actor + DaObjLudwig::OFFSET_UNK_734) as u32,
        1,
    );
    DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_CC3C))));
    DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_CC50))));
}

/// Per-frame step of the lift: model, animation and angle.
///
/// # Original
/// - Ghidra: `FUN_80715070` at `0x80715070` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80715070_FUN_80715070.c`
///
/// # Arguments
/// * `actor` - live lift object; animation block `+0x554`, angle `+0x104`,
///   cached angle `+0x5C4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs virtual `+0x14` on `+0x554`, `0x8006CDE0`, [`convert_frame_to_angle_80714eb0`],
/// `0x800955F0` and copies the halfword at `+0x104` to `+0x5C4`.
///
/// # Safety
/// `actor` must be live and its animation objects initialised.
///
/// # Confidence
/// high - the call list and the final copy are literal.
pub unsafe fn da_obj_ludwig_execute_state_battle_ready(actor: usize) {
    vmethod0(actor + DaObjLudwig::OFFSET_TEX_SRT_ANIM, 0x14);
    abi_call1!(0x8006_CDE0, actor);
    platform::in_frame(crate::platform::rel(0x8071_4EB0u32), || convert_frame_to_angle_80714eb0(actor));
    abi_call1!(0x8009_55F0, actor);
    DaObjLudwig::at(actor).set_saved_angle_z(DBaseActor::at(actor as usize).angle().z() as u16);
}

/// Per-frame step of the lift with the curve driver and the spark effect.
///
/// # Original
/// - Ghidra: `FUN_807150F0` at `0x807150f0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807150f0_FUN_807150f0.c`
///
/// # Arguments
/// * `actor` - live lift object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`drive_lift_along_curve_80714d40`], `0x8006CDE0`, [`convert_frame_to_angle_80714eb0`], `0x800955F0`, copies
/// the halfword at `+0x104` to `+0x5C4` and finally runs the spark spawn
/// [`spawn_lift_spark_80714f40`].
///
/// # Safety
/// `actor` must be live and all sub-objects initialised.
///
/// # Confidence
/// high - all six calls and the copy are literal.
pub unsafe fn da_obj_ludwig_execute_state_battle(actor: usize) {
    platform::in_frame(crate::platform::rel(0x8071_4D40u32), || drive_lift_along_curve_80714d40(actor));
    abi_call1!(0x8006_CDE0, actor);
    platform::in_frame(crate::platform::rel(0x8071_4EB0u32), || convert_frame_to_angle_80714eb0(actor));
    abi_call1!(0x8009_55F0, actor);
    DaObjLudwig::at(actor).set_saved_angle_z(DBaseActor::at(actor as usize).angle().z() as u16);
    platform::in_frame(crate::platform::rel(0x8071_4F40u32), || spawn_lift_spark_80714f40(actor));
}

/// Per-frame step of the lift that also decays the `+0x75C` rate.
///
/// # Original
/// - Ghidra: `FUN_80715170` at `0x80715170` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80715170_FUN_80715170.c`
///
/// # Arguments
/// * `actor` - live lift object; rate `+0x75C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs [`drive_lift_along_curve_80714d40`], `0x8006CDE0`, [`convert_frame_to_angle_80714eb0`], `0x800955F0`, copies
/// `+0x104` to `+0x5C4`, multiplies `+0x75C` by `0x807CCC84` and resets it to
/// `0x807CCC50` when it drops below `0x807CCC88`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the compare and both constants are literal.
pub unsafe fn da_obj_ludwig_execute_state_end_demo(actor: usize) {
    platform::in_frame(crate::platform::rel(0x8071_4D40u32), || drive_lift_along_curve_80714d40(actor));
    abi_call1!(0x8006_CDE0, actor);
    platform::in_frame(crate::platform::rel(0x8071_4EB0u32), || convert_frame_to_angle_80714eb0(actor));
    abi_call1!(0x8009_55F0, actor);
    let floor = platform::read_f32(crate::platform::rel(0x807C_CC88));
    let rate = DaObjLudwig::at(actor).amplitude() * platform::read_f32(crate::platform::rel(0x807C_CC84));
    DaObjLudwig::at(actor).set_saved_angle_z(DBaseActor::at(actor as usize).angle().z() as u16);
    DaObjLudwig::at(actor).set_amplitude(rate);
    if rate < floor {
        DaObjLudwig::at(actor).set_amplitude(platform::read_f32(crate::platform::rel(0x807C_CC50)));
    }
}


/// Factory for the Ludwig lift object: allocates `0x890` bytes and constructs it, returning the object or 0.
pub unsafe fn da_obj_ludwig_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x890);
    if object != 0 {
        platform::in_frame(crate::platform::rel(0x8071_44C0u32), || da_obj_ludwig_da_obj_ludwig_c(object as usize));
    }
    object as usize // r3: the new actor (the constructor returns it), or 0
}

/// Destroys the `0x890`-byte Ludwig lift object.
///
/// # Original
/// - Ghidra: `FUN_807151F0` at `0x807151f0` (348 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807151f0_FUN_807151f0.c`
///
/// # Arguments
/// * `actor` - object to tear down.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Tears the inline object at `+0x760` down (vtable `0x80329958`, then
/// `0x8016D4B0` and `0x802D7B20`), releases the two controller arrays with
/// `0x802DCA98`, the two inline chains with `0x802BE7C0`, the animation blocks
/// with `0x800E8160`, `0x801676A0`, `0x8016A340` and `0x80069060`, the base with
/// `0x80095130` and, when `free > 0`, `0x80162920`.
///
/// # Safety
/// `actor` must be a fully constructed object.
///
/// # Confidence
/// high - every guard and release call is literal.
pub unsafe fn da_obj_ludwig_destruct(actor: usize, free: i32) -> usize {
    if actor != 0 {
        let inline = (actor as u32).wrapping_add(DaObjLudwig::OFFSET_EFFECT as u32) as usize;
        if inline != 0 {
            platform::write_u32(inline, 0x8032_9958);
            abi_call1!(0x8016_D4B0, inline);
            abi_call2!(0x802D_7B20, inline, 0);
        }
        abi_call2!(0x800E_8160, actor + DaObjLudwig::OFFSET_UNK_734, 0xFFFF_FFFF);
        abi_call4!(0x802D_CA98, actor + DaObjLudwig::OFFSET_UNK_6D4, crate::platform::rel(0x8068_5BA0u32), 0x18, 4);
        if (actor as u32).wrapping_add(DaObjLudwig::OFFSET_UNK_6B8 as u32) != 0 {
            abi_call2!(0x802B_E7C0, actor + DaObjLudwig::OFFSET_UNK_6C4, 0xFFFF_FFFF);
            abi_call2!(0x802B_E7C0, actor + DaObjLudwig::OFFSET_UNK_6B8, 0);
        }
        abi_call2!(0x800E_8160, actor + DaObjLudwig::OFFSET_UNK_6A0, 0xFFFF_FFFF);
        abi_call4!(0x802D_CA98, actor + DaObjLudwig::OFFSET_UNK_600, crate::platform::rel(0x8067_2BE0u32), 0x28, 4);
        if (actor as u32).wrapping_add(DaObjLudwig::OFFSET_UNK_5E4 as u32) != 0 {
            abi_call2!(0x802B_E7C0, actor + DaObjLudwig::OFFSET_UNK_5F0, 0xFFFF_FFFF);
            abi_call2!(0x802B_E7C0, actor + DaObjLudwig::OFFSET_UNK_5E4, 0);
        }
        if (actor as u32).wrapping_add(DaObjLudwig::OFFSET_UNK_584 as u32) != 0 {
            abi_call2!(0x800D_AE00, actor + DaObjLudwig::OFFSET_UNK_584, 0);
        }
        abi_call2!(0x8016_76A0, actor + DaObjLudwig::OFFSET_TEX_SRT_ANIM, 0xFFFF_FFFF);
        abi_call2!(0x8016_A340, actor + DaObjLudwig::OFFSET_MODEL, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, actor + DaObjLudwig::OFFSET_ALLOCATOR_524, 0xFFFF_FFFF);
        abi_call2!(0x8009_5130, actor, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, actor);
        }
    }
    actor
}

/// Releases a lift object's base state and optionally frees its storage.
///
/// # Original
/// - Ghidra: `FUN_80715690` at `0x80715690` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80715690_FUN_80715690.c`
///
/// # Arguments
/// * `state` - object base; null is accepted.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `state`, matching the C.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live object.
///
/// # Confidence
/// high - the guards and both calls are literal.
pub unsafe fn destroy_state_object_80715690(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_807157b0` at `0x807157B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807157b0_FUN_807157b0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_807157b0` at `0x807157B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807157b0_FUN_807157b0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_18_807157b0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_807157e0` at `0x807157E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807157e0_FUN_807157e0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_807157e0` at `0x807157E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807157e0_FUN_807157e0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_24_807157e0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
