//! `daEnItemIvy_c`: 17 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{PlayerRecord80429e98};
use crate::game::layouts::{ActUnk80a8aa90};
use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DaEnItemIvy, FBase};
use crate::game::layouts::{DaEnItemIvyBase};


/// Runs the `0x27B` effect at the actor position and arms the attach timer.
///
/// `0x8006A4B0` copies the position into a 16-byte scratch vector,
/// `0x80198C30` starts effect `0x27B`, then `+0x6F4 = 1` and `+0x6F8 = 0x10`.
///
/// # Original
/// - Ghidra: `FUN_80a8b370` at `0x80A8B370` (104 bytes)
/// - Symbol: `daEnItemIvy_c::initializeState_Move()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8b370_FUN_80a8b370.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `block_tsuta` actor.
///
/// # Side effects
/// Starts an effect and writes `+0x6F4`/`+0x6F8`.
///
/// # Safety
/// The sound/effect manager at `0x80429D60` and the position must be valid.
///
/// # Confidence
/// high - four calls/stores and the effect id are explicit.
pub unsafe fn initialize_state_move_80a8b370(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u8; 16]);
    call2(
        FN_8006A4B0,
        position.as_mut_ptr() as u32,
        (actor + DBaseActor::OFFSET_POS) as u32,
    );
    call4(
        FN_80198C30,
        platform::read_u32(DAT_80429D60),
        0x27B,
        position.as_mut_ptr() as u32,
        0,
    );
    DaEnItemIvy::at(actor).set_unk_6f4(1);
    DaEnItemIvy::at(actor).set_unk_6f8(0x10);
}

/// Per-frame handler: animation updates, rate step, floor re-test and state
/// fallback.
///
/// The collision timer `+0x6F8` decrements first. Both animation holders
/// advance through their vtable slots (`+0x54C` `+0x1C`, `+0x5C8` `+0x14`),
/// then [`step_ivy_anim_rate_80a8b300`] steps the rate. Once the timer is zero, a non-blocked
/// [`test_ivy_step_target_80a8b230`] clears `+0x6F4`; a blocked probe with `+0x6F4 == 0` enters
/// the state record `0x80B73C38`.
///
/// # Original
/// - Ghidra: `FUN_80a8b3f0` at `0x80A8B3F0` (184 bytes)
/// - Symbol: `daEnItemIvy_c::executeState_Move()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8b3f0_FUN_80a8b3f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `block_tsuta` actor.
///
/// # Side effects
/// Advances two holders, writes `+0x6F8`/`+0x6F4` and may switch state.
///
/// # Safety
/// Both holders and their vtables must be live.
///
/// # Confidence
/// high - every call and the two timer paths are explicit; the export omits
/// the receiver of the first virtual call, `r3` still carries `+0x54C`.
pub unsafe fn execute_state_move_80a8b3f0(actor: usize) {
    if DaEnItemIvy::at(actor).unk_6f8() != 0 {
        DaEnItemIvy::at(actor).set_unk_6f8(DaEnItemIvy::at(actor).unk_6f8() - 1);
    }

    let animation_vtable = DaEnItemIvy::at(actor).unk_54c() as usize;
    call1(
        FBase::at(animation_vtable).manager().connect_node().next() as usize,
        (actor + DaEnItemIvy::OFFSET_UNK_54C) as u32,
    );
    let sub_vtable = DaEnItemIvy::at(actor).unk_5c8() as usize;
    call1(
        FBase::at(sub_vtable).manager().connect_node().child() as usize,
        (actor + DaEnItemIvy::OFFSET_UNK_5C8) as u32,
    );

    step_ivy_anim_rate_80a8b300(actor);
    if DaEnItemIvy::at(actor).unk_6f8() == 0 {
        if crate::platform::in_frame(crate::platform::rel(0x80A8_B230u32), || test_ivy_step_target_80a8b230(actor)) == 0 {
            DaEnItemIvy::at(actor).set_unk_6f4(0);
        } else if DaEnItemIvy::at(actor).unk_6f4() == 0 {
            switch_state(actor, crate::platform::rel(DESC_80B73C38));
        }
    }
}

/// Per-frame variant that advances the second holder only on a tick bit.
///
/// [`step_ivy_anim_rate_80a8b300`] steps the rate, `0x80168080` advances the holder at
/// `+0x58C`, and `0x802DCC4C` (the time-base read) decides whether the
/// `+0x54C` holder advances: it is skipped when the low nibble is zero.
/// The `+0x5C8` holder always advances.
///
/// # Original
/// - Ghidra: `FUN_80a8b4d0` at `0x80A8B4D0` (104 bytes)
/// - Symbol: `daEnItemIvy_c::executeState_Wait()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8b4d0_FUN_80a8b4d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `block_tsuta` actor.
///
/// # Side effects
/// Writes `+0x6E4` and advances up to three holders.
///
/// # Safety
/// All holders must be live.
///
/// # Confidence
/// high - the mask and both holder calls are explicit; the export prints
/// `FUN_80a8b300()` without the actor, which `r3` still carries.
pub unsafe fn execute_state_wait_80a8b4d0(actor: usize) {
    step_ivy_anim_rate_80a8b300(actor);
    // observed: the frame 0x80168080 returns is still in f1 for the
    // float-to-unsigned conversion 0x802DCC4C.
    let frame = call1_ret_f32(FN_80168080, (actor + 0x58C) as u32);

    let ticks = crate::platform::guest_fn!(FN_802DCC4C, fn(f32) -> u32)(frame);
    if (ticks & 0xF) != 0 {
        let animation_vtable = DaEnItemIvy::at(actor).unk_54c() as usize;
        call1(
            FBase::at(animation_vtable).manager().connect_node().next() as usize,
            (actor + DaEnItemIvy::OFFSET_UNK_54C) as u32,
        );
    }
    let sub_vtable = DaEnItemIvy::at(actor).unk_5c8() as usize;
    call1(
        FBase::at(sub_vtable).manager().connect_node().child() as usize,
        (actor + DaEnItemIvy::OFFSET_UNK_5C8) as u32,
    );
}

/// Advances the two animation holders without touching the rate.
///
/// # Original
/// - Ghidra: `FUN_80a8b560` at `0x80A8B560` (80 bytes)
/// - Symbol: `daEnItemIvy_c::executeState_DemoWait()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8b560_FUN_80a8b560.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `block_tsuta` actor.
///
/// # Side effects
/// Two virtual updates.
///
/// # Safety
/// Both holders and their vtables must be live.
///
/// # Confidence
/// high - both calls and their receivers are explicit.
pub unsafe fn execute_state_demo_wait(actor: usize) {
    let animation_vtable = DaEnItemIvy::at(actor).unk_54c() as usize;
    call1(
        FBase::at(animation_vtable).manager().connect_node().next() as usize,
        (actor + DaEnItemIvy::OFFSET_UNK_54C) as u32,
    );
    let sub_vtable = DaEnItemIvy::at(actor).unk_5c8() as usize;
    call1(
        FBase::at(sub_vtable).manager().connect_node().child() as usize,
        (actor + DaEnItemIvy::OFFSET_UNK_5C8) as u32,
    );
}


/// Allocates and constructs one `block_tsuta` actor (size `0x700`).
///
/// Observed layout: class vtable `0x80B4EF18` at `+0x060`; the embedded
/// sub-object vtable `0x80B4F198` at `+0x524` with a back-pointer at `+0x528`;
/// a `0x80069020` model at `+0x52C`; a `0x80169CD0` animation holder at
/// `+0x54C`; a `0x80168D10` holder at `+0x58C` rewritten to `0x80B330E0`; a
/// `0x803295D8`/`0x80329578` pair ending at `+0x5C8`; an `0x8016A5E0`
/// sub-object at `+0x5D4`; and the collision object `0x8007F7A0` at `+0x5F4`.
///
/// # Original
/// - Ghidra: `FUN_80a8a970` at `0x80A8A970` (212 bytes)
/// - Symbol: `daEnItemIvy_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8a970_FUN_80a8a970.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the `0x700`-byte allocation fails.
///
/// # Side effects
/// Allocates heap memory and runs the base constructor and five holder
/// initialisers.
///
/// # Safety
/// The allocator and constructors must be callable. The export prints the base
/// constructor call without its receiver; `r3` still carries the new actor.
///
/// # Confidence
/// high - every allocation, store and call is explicit.
pub unsafe fn class_init_80a8a970() -> usize {
    let base = call1(FN_801628C0, 0x700) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + DBase::OFFSET_VPTR, crate::platform::rel(VT_BLOCK_TSUTA) as u32);
        DaEnItemIvyBase::at(base).set_unk_524(crate::platform::rel(VT_BLOCK_TSUTA_SUB) as u32);
        DaEnItemIvyBase::at(base).set_unk_528(base as u32);
        call1(FN_80069020, (base + 0x52C) as u32);
        DaEnItemIvyBase::at(base).set_unk_548(0);
        call1(FN_80169CD0, (base + 0x54C) as u32);
        call1(FN_80168D10, (base + DaEnItemIvyBase::OFFSET_UNK_58C) as u32);
        DaEnItemIvyBase::at(base).set_unk_58c(crate::platform::rel(0x80B3_30E0));
        DaEnItemIvyBase::at(base).set_unk_5c4(0);
        DaEnItemIvyBase::at(base).set_unk_5c8(0x8032_95D8);
        DaEnItemIvyBase::at(base).set_unk_5cc(0);
        DaEnItemIvyBase::at(base).set_unk_5d0(0);
        call1(FN_8016A5E0, (base + 0x5D4) as u32);
        DaEnItemIvyBase::at(base).set_unk_5c8(0x8032_9578);
        DaEnItemIvyBase::at(base).set_unk_5f0(0);
        call1(FN_8007F7A0, (base + 0x5F4) as u32);
    }
    base
}

/// Variant initialiser: reads the two setup nibbles, binds the model, enters
/// one of the two state records and arms the collision box.
///
/// Observed sequence:
///
/// 1. `+0x6E8 = setup & 0xF`, `+0x6EC = (setup >> 4) & 0xF`. Variant `1`
///    nudges `+0xB0` by `16.0`.
/// 2. `+0x6E4 = 1.0`, the three angles are cleared, and `0x80A8AE30` binds the
///    model and clips.
/// 3. Variant `0`: `+0x6F0 = 0`, `+0x6E4 = 0.0`, the `0x8000` angle is set for
///    side `3`, then `0x80A8ACF0` rebuilds the matrix and the state record
///    `0x80B73BF8` is entered.
/// 4. Other variants: bit `0x08` of `+0x38E` is cleared, state `0x80B73C78`
///    is entered, then `0x80A8ACF0` runs and the probe height becomes
///    `+0x6DC - +0xB0`.
/// 5. The two stack vectors `(-8.0, height, 8.0, 0, 0, 0)` and `(1, 1, 1)`
///    are passed to `0x8007FB10`, then `+0x6C0 = 9`, `+0x6C4 = 0xE0000000`
///    and the collision object is enabled with `0x8007F900`.
///
/// # Original
/// - Ghidra: `FUN_80a8aa90` at `0x80A8AA90` (412 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8aa90_FUN_80a8aa90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - freshly constructed `block_tsuta` actor.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Writes the variant fields, the transform, the collision box and switches
/// state through the class vtable slot `+0xD4`.
///
/// # Safety
/// The actor, its model holders and the collision object must be live.
///
/// # Confidence
/// high - every branch, constant and store is explicit; the stack vectors are
/// modelled with the same word layout the export prints.
pub unsafe fn init_item_ivy_variant_80a8aa90(actor: usize) -> u32 {
    let setup = FBase::at(actor).params();
    let variant = setup & 0xF;
    DaEnItemIvy::at(actor).set_unk_6e8(variant);
    DaEnItemIvy::at(actor).set_unk_6ec((setup >> 4) & 0xF);
    if variant == 1 {
        ActUnk80a8aa90::at(actor).set_unk_b0(DBaseActor::at(actor).pos().y() + read_f32(crate::platform::rel(DAT_80B2E744)));
    }
    DaEnItemIvy::at(actor).set_unk_6e4(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E748))));
    DBaseActor::at(actor).angle().set_x((0) as i16);
    DBaseActor::at(actor).angle().set_y((0) as i16);
    DBaseActor::at(actor).angle().set_z((0) as i16);
    crate::platform::in_frame(crate::platform::rel(0x80A8_AE30u32), || {
        bind_tsuta_model_80a8ae30(actor)
    });

    // The collision descriptor also includes the three zero words at r1+0x24..0x2C.
    let mut probe = crate::platform::GuestLocal::at_frame(0x14, [0u32; 7]);
    if DaEnItemIvy::at(actor).unk_6e8() == 0 {
        DaEnItemIvy::at(actor).set_unk_6f0(0);
        DaEnItemIvy::at(actor).set_unk_6e4(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E74C))));
        if DaEnItemIvy::at(actor).unk_6ec() == 3 {
            DBaseActor::at(actor).angle().set_z((0x8000 as u16) as i16);
        }
        probe[1] = platform::read_u32(crate::platform::rel(DAT_80B2E74C));
        crate::platform::in_frame(crate::platform::rel(0x80A8_ACF0u32), || {
            rebuild_ivy_matrix_80a8acf0(actor)
        });
        switch_state(actor, crate::platform::rel(DESC_80B73BF8));
    } else {
        DActor::at(actor).set_exec_stop_mask(DActor::at(actor).exec_stop_mask() & 0xF7);
        switch_state(actor, crate::platform::rel(DESC_80B73C78));
        crate::platform::in_frame(crate::platform::rel(0x80A8_ACF0u32), || {
            rebuild_ivy_matrix_80a8acf0(actor)
        });
        probe[1] = (DaEnItemIvy::at(actor).unk_6dc() - DBaseActor::at(actor).pos().y()).to_bits();
    }
    probe[0] = platform::read_u32(crate::platform::rel(DAT_80B2E750));
    probe[2] = platform::read_u32(crate::platform::rel(DAT_80B2E754));
    probe[3] = platform::read_u32(crate::platform::rel(DAT_80B2E74C));

    let mut extent = crate::platform::GuestLocal::at_frame(8, [platform::read_u32(crate::platform::rel(DAT_80B2E748)); 3]);
    call6(
        FN_8007FB10,
        (actor + 0x5F4) as u32,
        actor as u32,
        probe.as_mut_ptr() as u32,
        1,
        DActor::at(actor).layer() as u32,
        extent.as_mut_ptr() as u32,
    );

    DaEnItemIvy::at(actor).set_unk_6c0(9);
    DaEnItemIvy::at(actor).set_unk_6c4(0xE000_0000);
    call1(FN_8007F900, (actor + 0x5F4) as u32);
    1
}

/// Pushes the collision object's update (`0x8007F950`) and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_80a8acc0` at `0x80A8ACC0` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8acc0_FUN_80a8acc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `block_tsuta` actor.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// One collision update.
///
/// # Safety
/// The collision object at `+0x5F4` must be live.
///
/// # Confidence
/// high - one call and one constant.
pub unsafe fn forward_to_d_bg_ctr_release_80a8acc0(actor: usize) -> u32 {
    call1(FN_8007F950, (actor + 0x5F4) as u32);
    1
}

/// Rebuilds the actor matrix from the position, the three angles and the unit
/// scale, then stores the translation of animation matrix slot `0x1D`.
///
/// When `+0x6E8 == 0` the local y copy is nudged by `+1.0` for side `3` and by
/// `-1.0` otherwise; the actor's own `+0xB0` is not written. `0x801C0BD0`
/// builds the matrix at `+0x7C`, the three `0x8016E...` helpers apply the
/// angles `+0x102`, `+0x100` and `+0x104`, and `0x8016A170`/`0x8016A150`/
/// `0x8016A1A0` commit it to the animation holder at `+0x54C` with scale
/// `(1.0, 1.0, 1.0)`.
///
/// # Original
/// - Ghidra: `FUN_80a8acf0` at `0x80A8ACF0` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8acf0_FUN_80a8acf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `block_tsuta` actor.
///
/// # Side effects
/// Writes the matrix at `+0x7C`, the holder transform and the three words at
/// `+0x6D8..+0x6E0`.
///
/// # Safety
/// The animation holder at `+0x54C` and its resource at `+0x548` must be live.
///
/// # Confidence
/// high - the matrix path and all six calls are explicit; words 3/7/11 of the
/// 3x4 output are the translation by definition of `0x80168180`.
pub unsafe fn rebuild_ivy_matrix_80a8acf0(actor: usize) {
    let mut position = [
        DBaseActor::at(actor).pos().x().to_bits(),
        DBaseActor::at(actor).pos().y().to_bits(),
        DBaseActor::at(actor).pos().z().to_bits(),
    ];
    let angles = [
        DBaseActor::at(actor).angle().x() as u16,
        DBaseActor::at(actor).angle().y() as u16,
        DBaseActor::at(actor).angle().z() as u16,
    ];

    if DaEnItemIvy::at(actor).unk_6e8() == 0 {
        let step = read_f32(crate::platform::rel(DAT_80B2E748));
        let y = f32::from_bits(position[1]);
        position[1] = if DaEnItemIvy::at(actor).unk_6ec() == 3 {
            (y + step).to_bits()
        } else {
            (y - step).to_bits()
        };
    }

    call4_f64x3(
        FN_801C0BD0,
        f32::from_bits(position[0]) as f64,
        f32::from_bits(position[1]) as f64,
        f32::from_bits(position[2]) as f64,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );

    // observed: the middle angle goes to 0x8016EDD0, the first to 0x8016ECB0
    // and the third to 0x8016EEF0.
    let mut middle_angle = crate::platform::GuestLocal::at_frame(0x10, [angles[1]]);
    call2(
        FN_8016EDD0,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
        middle_angle.as_mut_ptr() as u32,
    );
    let mut first_angle = crate::platform::GuestLocal::at_frame(0xC, [angles[0]]);
    call2(
        FN_8016ECB0,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
        first_angle.as_mut_ptr() as u32,
    );
    let mut third_angle = crate::platform::GuestLocal::at_frame(8, [angles[2]]);
    call2(
        FN_8016EEF0,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
        third_angle.as_mut_ptr() as u32,
    );

    call2(FN_8016A170, (actor + DaEnItemIvy::OFFSET_UNK_54C) as u32, (actor + DBaseActor::OFFSET_MATRIX) as u32);
    let mut scale = crate::platform::GuestLocal::at_frame(
        0x1C,
        [platform::read_u32(crate::platform::rel(DAT_80B2E748)); 3],
    );
    call2(
        FN_8016A150,
        (actor + DaEnItemIvy::OFFSET_UNK_54C) as u32,
        scale.as_mut_ptr() as u32,
    );
    call2(FN_8016A1A0, (actor + DaEnItemIvy::OFFSET_UNK_54C) as u32, 0);

    let mut matrix = crate::platform::GuestLocal::at_frame_unwritten(0x38, [0u32; 12]);
    call3(
        FN_80168180,
        (actor + DaEnItemIvy::OFFSET_UNK_54C) as u32,
        0x1D,
        matrix.as_mut_ptr() as u32,
    );
    DaEnItemIvy::at(actor).set_unk_6d8(matrix[3]);
    DaEnItemIvy::at(actor).set_unk_6dc(f32::from_bits(matrix[7]));
    DaEnItemIvy::at(actor).set_unk_6e0(matrix[11]);
}

/// Loads the `block_tsuta` model and both animation sets.
///
/// Observed layout: `0x800690C0` initialises the model holder at `+0x52C`,
/// `0x800DF180` loads `g3d/block_tsuta.brres` into `+0x548`, and `0x80169D90`
/// binds the `block_tsuta` model into the holder at `+0x54C`. Variant `0`
/// also attaches the `+0x524` sub-object and binds the `up_anim` clip with
/// flag `1`; every other variant binds the `wait` clip with flag `0`. Both
/// paths then bind `up_anim` a second time through `0x80167420`/`0x80167800`
/// on the holder at `+0x5C8`.
///
/// # Original
/// - Ghidra: `FUN_80a8ae30` at `0x80A8AE30` (504 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8ae30_FUN_80a8ae30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `block_tsuta` actor whose variant is already stored at
///   `+0x6E8`.
///
/// # Side effects
/// Allocates the model resource, writes `+0x548` and rebinds three holders.
///
/// # Safety
/// All holders must be constructed and the resource loader callable.
///
/// # Confidence
/// high - every call, string and flag is explicit; only the roles of the two
/// animation holders are inferred from their vtables.
pub unsafe fn bind_tsuta_model_80a8ae30(actor: usize) {
    call5(
        FN_800690C0,
        (actor + 0x52C) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let resource = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(STR_BLOCK_TSUTA) as u32,
        crate::platform::rel(STR_G3D_BLOCK_TSUTA) as u32,
    );
    DaEnItemIvy::at(actor).set_unk_548(resource);

    let model = call2(FN_80239E30, (actor + DaEnItemIvy::OFFSET_UNK_548) as u32, crate::platform::rel(STR_BLOCK_TSUTA) as u32);
    let mut model_slot = crate::platform::GuestLocal::at_frame(0x20, [model]);
    call6(
        FN_80169D90,
        (actor + DaEnItemIvy::OFFSET_UNK_54C) as u32,
        model_slot.as_mut_ptr() as u32,
        (actor + 0x52C) as u32,
        0x224,
        1,
        0,
    );
    call1(FN_80064BF0, (actor + DaEnItemIvy::OFFSET_UNK_54C) as u32);

    if DaEnItemIvy::at(actor).unk_6e8() == 0 {
        call2(FN_8016A000, (actor + DaEnItemIvy::OFFSET_UNK_54C) as u32, (actor + 0x524) as u32);
        let animation = call2(FN_8023A0B0, (actor + DaEnItemIvy::OFFSET_UNK_548) as u32, crate::platform::rel(STR_UP_ANIM) as u32);
        let mut model_slot = crate::platform::GuestLocal::at_frame(0x1C, [model]);
        let mut animation_slot = crate::platform::GuestLocal::at_frame(0x18, [animation]);
        call5(
            FN_801650D0,
            (actor + 0x58C) as u32,
            model_slot.as_mut_ptr() as u32,
            animation_slot.as_mut_ptr() as u32,
            (actor + 0x52C) as u32,
            0,
        );
        let mut clip = crate::platform::GuestLocal::at_frame(0x2C, [animation]);
        call4(
            FN_801651F0,
            (actor + 0x58C) as u32,
            (actor + DaEnItemIvy::OFFSET_UNK_54C) as u32,
            clip.as_mut_ptr() as u32,
            1,
        );
        call3_f64(
            FN_80169F80,
            read_f32(crate::platform::rel(DAT_80B2E748)) as f64,
            (actor + DaEnItemIvy::OFFSET_UNK_54C) as u32,
            (actor + 0x58C) as u32,
        );
    } else {
        let animation = call2(
            FN_8023A0B0,
            (actor + DaEnItemIvy::OFFSET_UNK_548) as u32,
            crate::platform::rel(STR_WAIT_80B4EF00) as u32,
        );
        let mut model_slot = crate::platform::GuestLocal::at_frame(0x14, [model]);
        let mut animation_slot = crate::platform::GuestLocal::at_frame(0x10, [animation]);
        call5(
            FN_801650D0,
            (actor + 0x58C) as u32,
            model_slot.as_mut_ptr() as u32,
            animation_slot.as_mut_ptr() as u32,
            (actor + 0x52C) as u32,
            0,
        );
        let mut clip = crate::platform::GuestLocal::at_frame(0x28, [animation]);
        call4(
            FN_801651F0,
            (actor + 0x58C) as u32,
            (actor + DaEnItemIvy::OFFSET_UNK_54C) as u32,
            clip.as_mut_ptr() as u32,
            0,
        );
        call3_f64(
            FN_80169F80,
            read_f32(crate::platform::rel(DAT_80B2E748)) as f64,
            (actor + DaEnItemIvy::OFFSET_UNK_54C) as u32,
            (actor + 0x58C) as u32,
        );
    }

    let animation = call2(FN_8023A270, (actor + DaEnItemIvy::OFFSET_UNK_548) as u32, crate::platform::rel(STR_UP_ANIM) as u32);
    let mut model_slot = crate::platform::GuestLocal::at_frame(0xC, [model]);
    let mut animation_slot = crate::platform::GuestLocal::at_frame(8, [animation]);
    call6(
        FN_80167420,
        (actor + DaEnItemIvy::OFFSET_UNK_5C8) as u32,
        model_slot.as_mut_ptr() as u32,
        animation_slot.as_mut_ptr() as u32,
        (actor + 0x52C) as u32,
        0,
        1,
    );
    let mut clip = crate::platform::GuestLocal::at_frame(0x24, [animation]);
    call5(
        FN_80167800,
        (actor + DaEnItemIvy::OFFSET_UNK_5C8) as u32,
        (actor + DaEnItemIvy::OFFSET_UNK_54C) as u32,
        clip.as_mut_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(DAT_80B2E748)) as f64,
        (actor + DaEnItemIvy::OFFSET_UNK_54C) as u32,
        (actor + DaEnItemIvy::OFFSET_UNK_5C8) as u32,
    );
    call1(FN_800690E0, (actor + 0x52C) as u32);
}

/// Probes for a floor ahead of the actor and reports whether it is blocked.
///
/// Builds a probe position `(+0xAC, +0x6DC + dy, +0xB4)` from the actor, looks
/// up the player object `0x80429E98 + player_index * 0x3B0` (cleared when its
/// `+0x2C` is zero), and asks `0x8008E770` for the side. The result is `1`
/// when:
///
/// * the side differs from `+0x349`, or
/// * `0x80070BA0(x, y, 0)` is non-zero, or
/// * `0x80070BF0(x, y, +0x38F)` is non-zero or equals `0x23`.
///
/// # Original
/// - Ghidra: `FUN_80a8b130` at `0x80A8B130` (256 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8b130_FUN_80a8b130.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `dy` - vertical offset added to `+0x6DC` for the probe.
/// * `actor` - `block_tsuta` actor being tested.
///
/// # Returns
/// `1` when the probe is blocked, `0` otherwise.
///
/// # Side effects
/// None; all three callees are queries.
///
/// # Safety
/// The player object and the two probe callees must be valid.
///
/// # Confidence
/// medium - the flow is explicit, but the roles of `0x8008E770` and of the
/// `0x23` result are inferred from their use as side/blocked flags.
pub unsafe fn check_ivy_floor_blocked_80a8b130(dy: f64, actor: usize) -> u32 {
    let mut probe = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).pos().x().to_bits(),
        ((DaEnItemIvy::at(actor).unk_6dc() as f64 + dy) as f32).to_bits(),
        DBaseActor::at(actor).pos().z().to_bits(),
    ]);

    let player_index =
        platform::read_u8(platform::read_u32(DAT_8042A1C8) as usize + 0x120E) as usize;
    let mut player = platform::read_u32(DAT_80429E98) as usize + player_index * 0x3B0;
    if PlayerRecord80429e98::at(player as usize).unk_2c() == 0 {
        player = 0;
    }

    let facing = DActor::at(actor).unk_349() as i8;
    let side = call2(FN_8008E770, player as u32, probe.as_mut_ptr() as u32) as u8 as i8;
    if side != facing {
        return 1;
    }

    let x = f32::from_bits(probe[0]) as f64;
    let y = f32::from_bits(probe[1]) as f64;
    let blocked = call3_f64_f64(FN_80070BA0, x, y, 0);
    // observed: `rlwinm r0,r3,0,24,31` at 0x80A8B1E8 keeps only the low byte of
    // the 0x80070BF0 result before both tests.
    let surface = call3_f64_f64(
        FN_80070BF0,
        x,
        y,
        DActor::at(actor).layer() as u32,
    ) & 0xFF;
    if blocked != 0 {
        return 1;
    }
    if surface != 0 {
        return 1;
    }
    if surface == 0x23 {
        return 1;
    }
    0
}

/// Decides whether the fall/step probe has reached its target and re-tests the
/// floor through [`check_ivy_floor_blocked_80a8b130`].
///
/// The target test depends on the side nibble: side `3` waits for
/// `+0x6DC - +0xB0 < -8.0`, the other sides for `8.0 < +0x6DC - +0xB0`. When
/// reached, the probe runs with `-12.0`/`12.0`; a non-zero result sets
/// `+0x6F0 = 1`. The function then always returns the result of a final probe
/// with `0.0`.
///
/// # Original
/// - Ghidra: `FUN_80a8b230` at `0x80A8B230` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8b230_FUN_80a8b230.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `block_tsuta` actor being stepped.
///
/// # Returns
/// The final `0.0`-offset probe result, or `0` when the target was not
/// reached.
///
/// # Side effects
/// May set `+0x6F0`.
///
/// # Safety
/// The probe callees and the player object must be valid.
///
/// # Confidence
/// high - both threshold comparisons and all three probe offsets are explicit.
pub unsafe fn test_ivy_step_target_80a8b230(actor: usize) -> u32 {
    let delta = DaEnItemIvy::at(actor).unk_6dc() - DBaseActor::at(actor).pos().y();
    let reached = if DaEnItemIvy::at(actor).unk_6ec() == 3 {
        delta < read_f32(crate::platform::rel(DAT_80B2E750))
    } else {
        read_f32(crate::platform::rel(DAT_80B2E754)) < delta
    };
    if !reached {
        return 0;
    }

    let probe = if DaEnItemIvy::at(actor).unk_6ec() == 3 {
        crate::platform::in_frame(crate::platform::rel(0x80A8_B130u32), || check_ivy_floor_blocked_80a8b130(read_f32(crate::platform::rel(DAT_80B2E758)) as f64, actor))
    } else {
        crate::platform::in_frame(crate::platform::rel(0x80A8_B130u32), || check_ivy_floor_blocked_80a8b130(read_f32(crate::platform::rel(DAT_80B2E75C)) as f64, actor))
    };
    if probe != 0 {
        DaEnItemIvy::at(actor).set_unk_6f0(1);
    }
    crate::platform::in_frame(crate::platform::rel(0x80A8_B130u32), || check_ivy_floor_blocked_80a8b130(read_f32(crate::platform::rel(DAT_80B2E74C)) as f64, actor))
}

/// Steps the animation rate `+0x6E4` toward `0.0` or `1.0` by `0.1`.
///
/// With `+0x6F0` set the rate decreases and clamps at `0.0`; otherwise it
/// increases and clamps at `1.0`. The comparisons reproduce the original
/// strict `0.0 <` / `1.0 >` guards.
///
/// # Original
/// - Ghidra: `FUN_80a8b300` at `0x80A8B300` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8b300_FUN_80a8b300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `block_tsuta` actor whose rate is stepped.
///
/// # Side effects
/// Writes `+0x6E4`.
///
/// # Safety
/// The rate fields at `+0x6E4`/`+0x6F0` must be readable.
///
/// # Confidence
/// high - one branch, one constant and two clamps.
pub unsafe fn step_ivy_anim_rate_80a8b300(actor: usize) {
    if DaEnItemIvy::at(actor).unk_6f0() != 0 {
        let next = DaEnItemIvy::at(actor).unk_6e4() - read_f32(crate::platform::rel(DAT_80B2E760));
        DaEnItemIvy::at(actor).set_unk_6e4(next);
        if 0.0 < next {
            return;
        }
        DaEnItemIvy::at(actor).set_unk_6e4(read_f32(crate::platform::rel(DAT_80B2E74C)));
        return;
    }

    let next = DaEnItemIvy::at(actor).unk_6e4() + read_f32(crate::platform::rel(DAT_80B2E760));
    DaEnItemIvy::at(actor).set_unk_6e4(next);
    if next < 1.0 {
        return;
    }
    DaEnItemIvy::at(actor).set_unk_6e4(read_f32(crate::platform::rel(DAT_80B2E748)));
}

/// Destructor: releases the collision object, the holders and the actor.
///
/// The order is `+0x5F4` (`0x8007F810`), `+0x5C8` (`0x801676A0`), `+0x58C`
/// (`0x80168D80`), `+0x54C` (`0x80169D20`), `+0x52C` (`0x80069060`), the
/// base teardown `0x80095130`, and - only for a positive `mode` - the
/// `0x80162920` deallocation.
///
/// # Original
/// - Ghidra: `FUN_80a8b5b0` at `0x80A8B5B0` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8b5b0_FUN_80a8b5b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor being destroyed; may be null.
/// * `mode` - positive values also free the actor.
///
/// # Returns
/// `actor`, unchanged.
///
/// # Side effects
/// Releases five sub-objects and may free the allocation.
///
/// # Safety
/// Every sub-object must be live; `mode > 0` must match the allocator used.
///
/// # Confidence
/// high - all six calls and the `> 0` guard are explicit.
pub unsafe fn delete_ivy_item_80a8b5b0(actor: usize, mode: i32) -> usize {
    if actor != 0 {
        call2(FN_8007F810, (actor + 0x5F4) as u32, 0xFFFF_FFFF);
        call2(
            FN_801676A0,
            (actor + DaEnItemIvy::OFFSET_UNK_5C8) as u32,
            0xFFFF_FFFF,
        );
        if (actor as u32).wrapping_add(0x58C) != 0 {
            call2(FN_80168D80, (actor + 0x58C) as u32, 0);
        }
        call2(
            FN_80169D20,
            (actor + DaEnItemIvy::OFFSET_UNK_54C) as u32,
            0xFFFF_FFFF,
        );
        call2(FN_80069060, (actor + 0x52C) as u32, 0xFFFF_FFFF);
        call2(FN_80095130, actor as u32, 0);
        if mode > 0 {
            call1(FN_80162920, actor as u32);
        }
    }
    actor
}

/// Common state callback of the small `0x528`-byte class.
///
/// Same body as [`delete_tsuta_state_80a8a5c0`]: `0x8015F800(state, 0)` and, for a positive
/// `mode`, `0x802B9280(state)`.
///
/// # Original
/// - Ghidra: `FUN_80a8b8d0` at `0x80A8B8D0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8b8d0_FUN_80a8b8d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered state object; may be null.
/// * `mode` - positive values request the second call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Two engine calls; the second only for a positive `mode`.
///
/// # Safety
/// `state` must be a live state object or null.
///
/// # Confidence
/// high - the three-way body is identical to the two callbacks above.
pub unsafe fn delete_ivy_state_80a8b8d0(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Height gate that feeds the `+0x5F4` float accumulator.
///
/// Returns while `+0x6E8` is set. Otherwise, depending on `+0x6EC == 3`, it
/// returns while `+0x6DC - +0xB0` is below (mode 3) or above (other modes) the
/// `0.0` limit; if the difference passes the gate it tail-calls `0x8007FD10`
/// with the difference still in `f1`.
///
/// # Original
/// - Ghidra: `FUN_80a8b0c0` at `0x80A8B0C0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8b0c0_FUN_80a8b0c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x6E8` is the gate, `+0x6EC` the mode, `+0x6DC` the
///   target height, `+0xB0` the current height and `+0x5F4` the accumulator.
///
/// # Side effects
/// Tail-branches to `0x8007FD10(diff, this + 0x5F4)`, which adds the difference
/// to the accumulator and mirrors it at `+0xB4` of that object.
///
/// # Safety
/// The actor must be live and the accumulator object must be constructible.
///
/// # Confidence
/// medium - the guards are literal, but the export renders the two `bclr`
/// forms as inverted `<=` tests; the bits are `bclr 4,0` (return unless
/// `f1 < f0`) and `bclr 4,1` (return unless `f1 > f0`), and the callee's role
/// is inferred from its disassembly.
pub unsafe fn gate_ivy_height_80a8b0c0(this: usize) {
    if DaEnItemIvy::at(this).unk_6e8() != 0 {
        return;
    }

    // observed: `fsubs f1,f2,f1` - target height minus current height.
    let diff = DaEnItemIvy::at(this).unk_6dc() - DBaseActor::at(this).pos().y();
    let limit = read_f32(crate::platform::rel(W139_DAT_80B2E74C));

    // observed: `bclr 4,0` (0x80A8B0F0) and `bclr 4,1` (0x80A8B118) branch when
    // the CR bit is CLEAR, i.e. they return on `diff >= limit` / `diff <= limit`.
    let delta = if DaEnItemIvy::at(this).unk_6ec() == 3 {
        if !(diff < limit) {
            return;
        }
        // observed: `fneg f1,f1` at 0x80A8B0F4, before the tail branch.
        -diff
    } else {
        if !(diff > limit) {
            return;
        }
        diff
    };

    // observed: the live f1 (the difference) is the callee's first argument.
    let _ = w139_call_f_u32(W139_FN_8007FD10, delta, (this + 0x5F4) as u32);
}

/// Forwards to the `0x802DCBFC` state destructor with a `+0x18` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a8b9f0` at `0x80A8B9F0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8b9f0_FUN_80a8b9f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x18`.
///
/// # Safety
/// The hidden `r12` this-adjustor must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn call_interface_slot_18_80a8b9f0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards to the `0x802DCBFC` state destructor with a `+0x24` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a8ba20` at `0x80A8BA20` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8ba20_FUN_80a8ba20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x24`.
///
/// # Safety
/// The hidden `r12` this-adjustor must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn call_interface_slot_24_80a8ba20(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
