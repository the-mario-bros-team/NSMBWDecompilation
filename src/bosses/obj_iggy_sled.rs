//! `daObjIggySled_c`: 18 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{RecDaObjIggySledUnk6d8};
use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DaObjIggySled};
use crate::game::bases::*;


/// Loads `g3d/sled_boss_iggy.brres` and its left sled runner.
///
/// # Original
/// `FUN_80709FC0`, `0x80709FC0`, 228 bytes,
/// `work/ghidra/rel-d_basesNP/export/80709fc0_FUN_80709fc0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - Iggy sled object; accessor `+0x524`, resource `+0x540`, model
///   `+0x544`, clip `+0x584`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the BRRES, binds `sled_boss_iggy`, attaches `sled_to_L` and releases
/// the accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both names and the binding are explicit.
pub unsafe fn load_sled_model_80709fc0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaObjIggySled::OFFSET_ALLOCATOR,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_51C8u32),
        crate::platform::rel(0x8080_51ACu32)
    );
    DaObjIggySled::at(actor).set_res_file(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaObjIggySled::OFFSET_RES_FILE, crate::platform::rel(0x8080_51C8u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaObjIggySled::OFFSET_MODEL,
        model_binding.as_mut_ptr() as u32,
        actor + DaObjIggySled::OFFSET_ALLOCATOR,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaObjIggySled::OFFSET_MODEL);

    let clip = abi_call2!(0x8023_A0B0, actor + DaObjIggySled::OFFSET_RES_FILE, crate::platform::rel(0x8080_51D8u32));
    let mut clip_model = crate::platform::GuestLocal::new( [model]);
    let mut clip_source = crate::platform::GuestLocal::new( [clip]);
    abi_call5!(
        0x8016_50D0,
        actor + DaObjIggySled::OFFSET_CHR_ANIM,
        clip_model.as_mut_ptr() as u32,
        clip_source.as_mut_ptr() as u32,
        actor + DaObjIggySled::OFFSET_ALLOCATOR,
        0
    );
    abi_call1!(0x8006_90E0, actor + DaObjIggySled::OFFSET_ALLOCATOR);
}

// ---------------------------------------------------------------------------
// Wave 93: the `0x8070` sled-brake actor and the `+0x544` model-lift family
//
// Two contiguous runs. The first (`0x8070A220..0x8070B3A0`) is the tail of a
// small actor that owns a `+0x6D8` source object and a sled (`sled_to_L` /
// `sled_to_R`) bound through `+0x540`/`+0x544`, with the brake interface at
// `+0x6AC` and the sound/effect interface at `+0x70C`. The second
// (`0x8070BAD0..0x8070C7A0`) is an unrelated actor whose animation holder is at
// `+0x544`, its model-binding cache at `+0x5BC`, and the effect interface at
// `+0x8C0`/`+0x9E8`.
// ---------------------------------------------------------------------------

/// Advances the sled actor one frame and returns `1`.
///
/// Ages the halfword timer at `+0x820`, ticks the state interface at `+0x394`
/// through virtual slot `+0x10`, then refreshes the animation block at `+0x5BC`
/// from the two-byte flag field at `+0x6FA` and releases it.
///
/// # Original
/// - Ghidra: `FUN_8070a220` at `0x8070A220` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070a220_FUN_8070a220.c`
///
/// # Arguments
/// * `owner` - live sled actor; timer `+0x820`, interface `+0x394`, animation
///   block `+0x5BC`, flag field `+0x6FA`.
///
/// # Returns
/// Always `1`, matching the C's `return 1;`.
///
/// # Side effects
/// Decrements `+0x820` while non-zero, dispatches the `+0x394` virtual slot
/// `+0x10`, and calls `0x8007FD80`/`0x8007FDA0` on the animation block.
///
/// # Safety
/// `owner` must be live and `+0x394` must hold an initialised state interface.
///
/// # Confidence
/// high - the guard, the decrement, the virtual slot and both calls are literal.
pub unsafe fn advance_sled_frame_8070a220(owner: usize) -> u32 {
    if DaObjIggySled::at(owner).unk_820() != 0 {
        DaObjIggySled::at(owner).set_unk_820(DaObjIggySled::at(owner).unk_820() - 1);
    }
    vmethod0(owner + DActorMultiState::OFFSET_STATE_MGR, 0x10);
    abi_call2!(0x8007_FD80, owner + DaObjIggySled::OFFSET_BG_COLLISION, owner + DaObjIggySled::OFFSET_UNK_6FA);
    abi_call1!(0x8007_FDA0, owner + DaObjIggySled::OFFSET_BG_COLLISION);
    1
}

/// Rebuilds the model transform and rebinds the animation block of the sled.
///
/// Writes the rotation matrix from the position at `+0xAC..+0xB4`, applies the
/// three angles `+0x104`/`+0x102`/`+0x100` (in that order), pushes the matrix
/// into the animation holder at `+0x544`, attaches the scale vector `+0xDC` and
/// commits the frame.
///
/// # Original
/// - Ghidra: `FUN_8070a3b0` at `0x8070A3B0` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070a3b0_FUN_8070a3b0.c`
///
/// # Arguments
/// * `owner` - live sled actor; position `+0xAC`, matrix `+0x7C`, angles
///   `+0x100..+0x104`, scale `+0xDC`, holder `+0x544`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites the `+0x7C` matrix and the `+0x544` holder's transform state.
///
/// # Safety
/// `owner` must be live with writable matrix and holder storage.
///
/// # Confidence
/// high - every offset, call and argument order is explicit; the angle setters
/// are applied z-then-y-then-x exactly as printed.
pub unsafe fn rebuild_sled_transform_8070a3b0(owner: usize) {
    call_f32x3_u32(
        0x801C_0BD0,
        DBaseActor::at(owner as usize).pos().x(),
        DBaseActor::at(owner as usize).pos().y(),
        DBaseActor::at(owner as usize).pos().z(),
        (owner + DBaseActor::OFFSET_MATRIX) as u32,
    );

    // observed: each setter receives a pointer to one halfword copy.
    let mut angle_z = crate::platform::GuestLocal::new( [(DBaseActor::at(owner as usize).angle().z() as u16)]);
    abi_call2!(0x8016_EEF0, owner + DBaseActor::OFFSET_MATRIX, angle_z.as_mut_ptr() as u32);
    let mut angle_y = crate::platform::GuestLocal::new( [(DBaseActor::at(owner as usize).angle().y() as u16)]);
    abi_call2!(0x8016_EDD0, owner + DBaseActor::OFFSET_MATRIX, angle_y.as_mut_ptr() as u32);
    let mut angle_x = crate::platform::GuestLocal::new( [(DBaseActor::at(owner as usize).angle().x() as u16)]);
    abi_call2!(0x8016_ECB0, owner + DBaseActor::OFFSET_MATRIX, angle_x.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, owner + DaObjIggySled::OFFSET_MODEL, owner + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, owner + DaObjIggySled::OFFSET_MODEL, owner + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, owner + DaObjIggySled::OFFSET_MODEL, 0);
}

/// Releases the sled animation block and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_8070a480` at `0x8070A480` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070a480_FUN_8070a480.c`
///
/// # Arguments
/// * `owner` - live sled actor; animation block `+0x5BC`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Calls `0x8007F950` on `+0x5BC`.
///
/// # Safety
/// `owner` must be live and `+0x5BC` an initialised animation block.
///
/// # Confidence
/// high - the single call and the constant return are literal.
pub unsafe fn forward_to_d_bg_ctr_release_8070a480(owner: usize) -> u32 {
    abi_call1!(0x8007_F950, owner + DaObjIggySled::OFFSET_BG_COLLISION);
    1
}

/// Resets the brake interface of the sled to its travel range.
///
/// Clears the `+0x6D8` source slot, seeds the three-word extent `+0x6E4..+0x6EC`
/// from the constant at `0x807CC89C`, hands the four travel bounds derived from
/// `+0x6A0`/`+0x6A4` to the brake interface's virtual slot `+0x0C`, and prepares
/// the direction/counter state at `+0x6DC..+0x700`.
///
/// # Original
/// - Ghidra: `FUN_8070a4b0` at `0x8070A4B0` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070a4b0_FUN_8070a4b0.c`
///
/// # Arguments
/// * `owner` - live sled actor; centre `+0x6A0`/`+0x6A4`, saved angle `+0x6C4`,
///   brake interface `+0x6AC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes eleven words/bytes and calls the interface slot `+0x0C` with four
/// floats (left, top, right, bottom of the travel box).
///
/// # Safety
/// `owner` must be live and `+0x6AC` must hold the brake interface.
///
/// # Confidence
/// medium - the stores and the four-float call are literal; the meaning of the
/// `0x807CC8BC`/`0x807CC8C0`/`0x807CC8C4` margins is `// inferred:` from the
/// min/max shape of the four arguments.
pub unsafe fn reset_brake_bounds_8070a4b0(owner: usize) {
    let zero = platform::read_u32(crate::platform::rel(0x807C_C89C));
    let half_width = platform::read_f32(crate::platform::rel(0x807C_C8BC));
    let top_margin = platform::read_f32(crate::platform::rel(0x807C_C8C0));
    let bottom_margin = platform::read_f32(crate::platform::rel(0x807C_C8C4));

    DaObjIggySled::at(owner).set_unk_6d8(0);
    DaObjIggySled::at(owner).set_unk_6ec(zero);
    DaObjIggySled::at(owner).set_unk_6e8(zero);
    DaObjIggySled::at(owner).set_unk_6e4(zero);

    let centre_x = DaObjIggySled::at(owner).unk_6a0();
    let centre_y = DaObjIggySled::at(owner).unk_6a4();
    let method = ptr_at((DaObjIggySled::at(owner).unk_6ac() as usize) + 0x0C);
    let set_bounds = crate::platform::guest_fn!(method, fn(u32, f32, f32, f32, f32));
    // observed: the four arguments are a min/max rectangle in the interface's
    // own plane; the margins come from three `.sdata` floats. r3 is the
    // embedded interface itself (`lwzu r12,0x6ac(r3)`).
    set_bounds(
        (owner + DaObjIggySled::OFFSET_UNK_6AC) as u32,
        half_width + centre_x,
        centre_y - top_margin,
        centre_x - half_width,
        bottom_margin + centre_y,
    );

    DaObjIggySled::at(owner).set_unk_6dc(f32::from_bits(DaObjIggySled::at(owner).unk_6c4().to_bits()));
    DaObjIggySled::at(owner).set_unk_6e0(f32::from_bits(zero));
    DaObjIggySled::at(owner).set_unk_6f0(2);
    DaObjIggySled::at(owner).set_unk_6f4(0);
    DaObjIggySled::at(owner).set_unk_6fc(0);
    DaObjIggySled::at(owner).set_unk_6f8(0);
    DaObjIggySled::at(owner).set_unk_6fa(0);
    DaObjIggySled::at(owner).set_unk_700(f32::from_bits(zero));
}

/// Binds the sled model selected by the current direction and rebinds the brake.
///
/// Picks `sled_to_L` or `sled_to_R` from the two-entry table at
/// `0x807CC8C8` using [`check_sled_phase_8070a6e0`], binds that model to the holder at
/// `+0x540`/`+0x544`, applies the clip `+0x584`, sets the two scale values and
/// then plays the brake sound through [`create_liftbrake_effect_8070a610`].
///
/// # Original
/// - Ghidra: `FUN_8070a570` at `0x8070A570` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070a570_FUN_8070a570.c`
///
/// # Arguments
/// * `owner` - live sled actor; model holder `+0x540`, animation holder
///   `+0x544`, clip `+0x584`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Replaces the bound model and clip, then calls [`create_liftbrake_effect_8070a610`].
///
/// # Safety
/// `owner` must be live and the two name pointers at `0x807CC8C8` valid.
///
/// # Confidence
/// medium - the export prints `FUN_8070a6e0()` without its argument, and the two
/// pointers are read from `.sdata` because their string values are not in the
/// C; everything else is literal.
pub unsafe fn bind_sled_animation_8070a570(owner: usize) {
    let names = [crate::platform::rel(0x807C_C8C8usize), crate::platform::rel(0x807C_C8CCusize)];
    let direction = check_sled_phase_8070a6e0(owner) as usize;
    // observed: the C's two-element local array holds the two name pointers and
    // is indexed by the 0/1 result of the phase test.
    let name = platform::read_u32(names[direction]) as usize;

    let clip = crate::platform::GuestLocal::at_frame(
        8,
        [abi_call2!(
            0x8023_A0B0,
            owner + DaObjIggySled::OFFSET_RES_FILE,
            name
        )],
    );
    abi_call4!(
        0x8016_51F0,
        owner + DaObjIggySled::OFFSET_CHR_ANIM,
        owner + DaObjIggySled::OFFSET_MODEL,
        clip.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_C89C)),
        (owner + DaObjIggySled::OFFSET_MODEL) as u32,
        (owner + DaObjIggySled::OFFSET_CHR_ANIM) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_C898)),
        (owner + DaObjIggySled::OFFSET_CHR_ANIM) as u32,
    );
    platform::in_frame(crate::platform::rel(0x8070_A610u32), || create_liftbrake_effect_8070a610(owner));
}

/// Plays the `Wm_ig_liftbrake` brake sound at the sled's current frame.
///
/// Samples the animation frame into a twelve-byte block, stores the sound id
/// from `0x807CC8D0` in the block's last word and dispatches it through the
/// sound interface's virtual slot `+0xA0`.
///
/// # Original
/// - Ghidra: `FUN_8070a610` at `0x8070A610` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070a610_FUN_8070a610.c`
///
/// # Arguments
/// * `owner` - live sled actor; animation holder `+0x544`, sound interface
///   `+0x70C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Emits one sound event named `Wm_ig_liftbrake` (`0x80805200`).
///
/// # Safety
/// `owner` must be live and `+0x70C` must hold the sound interface.
///
/// # Confidence
/// high - the buffer layout, the sound string, the id word and the six-argument
/// virtual call are explicit.
pub unsafe fn create_liftbrake_effect_8070a610(owner: usize) {
    // observed: the C declares 8 bytes of frame data followed by the id word.
    let mut parameters = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 3]);
    abi_call3!(0x8016_8230, owner + DaObjIggySled::OFFSET_MODEL, 1, parameters.as_mut_ptr() as u32);
    parameters[2] = platform::read_u32(crate::platform::rel(0x807C_C8D0));

    let method = ptr_at((DaObjIggySled::at(owner).effect() as usize) + 0xA0);
    abi_call6!(
        method,
        owner + DaObjIggySled::OFFSET_EFFECT,
        crate::platform::rel(0x8080_5200u32), // observed: "Wm_ig_liftbrake"
        0,
        parameters.as_mut_ptr() as u32,
        0,
        0
    );
}

/// Stops the sled's brake sound through the interface's virtual slot `+0xB0`.
///
/// # Original
/// - Ghidra: `FUN_8070a680` at `0x8070A680` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070a680_FUN_8070a680.c`
///
/// # Arguments
/// * `owner` - live sled actor; animation holder `+0x544`, sound interface
///   `+0x70C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Samples the current animation frame and dispatches a stop request.
///
/// # Safety
/// `owner` must be live and `+0x70C` must hold the sound interface.
///
/// # Confidence
/// high - the three calls and the 20-byte scratch block are literal.
pub unsafe fn follow_liftbrake_effect_8070a680(owner: usize) {
    let mut parameters = crate::platform::GuestLocal::new( [0u8; 20]);
    abi_call3!(0x8016_8230, owner + DaObjIggySled::OFFSET_MODEL, 1, parameters.as_mut_ptr() as u32);

    let method = ptr_at((DaObjIggySled::at(owner).effect() as usize) + 0xB0);
    abi_call4!(
        method,
        owner + DaObjIggySled::OFFSET_EFFECT,
        parameters.as_mut_ptr() as u32,
        0,
        0
    );
}

/// Reports whether the sled's source object is travelling in the expected phase.
///
/// Reads the source pointer at `+0x6D8` and accepts phase `1..3` when the source
/// mode is `0`, or phase `2..4` when it is `1`.
///
/// # Original
/// - Ghidra: `FUN_8070a6e0` at `0x8070A6E0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070a6e0_FUN_8070a6e0.c`
///
/// # Arguments
/// * `owner` - live sled actor; source pointer `+0x6D8`.
///
/// # Returns
/// `1` when the mode/phase pair matches, otherwise `0`.
///
/// # Side effects
/// None; the source object is only read.
///
/// # Safety
/// `+0x6D8` must be null or point to a live source object.
///
/// # Confidence
/// high - both unsigned range tests and the mode comparison are literal.
pub unsafe fn check_sled_phase_8070a6e0(owner: usize) -> u32 {
    let source = DaObjIggySled::at(owner as usize).unk_6d8() as usize;
    let mode = RecDaObjIggySledUnk6d8::at(source).unk_6dc();
    let phase = (RecDaObjIggySledUnk6d8::at(source).unk_6e0() as u32);

    if mode == 0 && phase.wrapping_sub(1) < 3 {
        return 1;
    }
    if mode == 1 && phase.wrapping_sub(2) < 3 {
        return 1;
    }
    0
}

/// Re-evaluates the sled's world-space anchor from the saved angle.
///
/// Calls the brake interface's virtual slot `+0x18` with the saved angle at
/// `+0x6DC` and the vertical constant `0x807CC8D4`, and copies the returned
/// three-word point into `+0x6E4..+0x6EC`.
///
/// # Original
/// - Ghidra: `FUN_8070a740` at `0x8070A740` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070a740_FUN_8070a740.c`
///
/// # Arguments
/// * `owner` - live sled actor; brake interface `+0x6AC`, angle `+0x6DC`,
///   anchor `+0x6E4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Overwrites the three-word anchor at `+0x6E4`.
///
/// # Safety
/// `owner` must be live and `+0x6AC` must hold the brake interface.
///
/// # Confidence
/// high - the virtual slot, its four arguments and the three stores are
/// literal.
pub unsafe fn da_obj_iggy_sled_initialize_state_move(owner: usize) {
    let mut point = crate::platform::GuestLocal::new( [0u32; 3]);
    call_f32x2_u32x2(
        ptr_at((DaObjIggySled::at(owner).unk_6ac() as usize) + 0x18),
        DaObjIggySled::at(owner as usize).unk_6dc(),
        platform::read_f32(crate::platform::rel(0x807C_C8D4)),
        point.as_mut_ptr() as u32,
        (owner + DaObjIggySled::OFFSET_UNK_6AC) as u32,
    );

    DaObjIggySled::at(owner as usize).set_unk_6e4(point[0]);
    DaObjIggySled::at(owner as usize).set_unk_6e8(point[1]);
    DaObjIggySled::at(owner as usize).set_unk_6ec(point[2]);
}

/// Steps the sled along its rail while the brake lever is held.
///
/// Ticks the `+0x544` holder, and while the source object's byte `+0x790` is
/// set it maps the source phase onto one of six recorded sample slots, advances
/// the travel angle by a distance-proportional step, re-evaluates the anchor,
/// and latches the brake engagement into `+0x6F8` (playing the brake sound on
/// the first engaged frame).
///
/// # Original
/// - Ghidra: `FUN_8070a7c0` at `0x8070A7C0` (752 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070a7c0_FUN_8070a7c0.c`
///
/// # Arguments
/// * `owner` - live sled actor; source pointer `+0x6D8`, sample bounds
///   `+0x6C0..+0x6CC`, travel angle `+0x6DC`, step `+0x6E0`, anchor `+0x6E4`,
///   slot `+0x6F0`, direction `+0x6F4`, state bytes `+0x6F8..+0x6FC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May write `+0x6DC..+0x700`, and calls [`bind_sled_animation_8070a570`] when the brake is first
/// engaged.
///
/// # Safety
/// `owner` must be live, `+0x6AC`/`+0x544` must hold their interfaces, and the
/// recorded slot `+0x6F0` must stay within `0..6`.
///
/// # Confidence
/// medium - all arithmetic and both interface calls are literal; the six-slot
/// sample table and the "phase to slot" mapping are `// inferred:` from the
/// index arithmetic, and the `CONCAT44(0x43300000, x ^ 0x80000000)` block is
/// documented as the compiler's signed-integer conversion.
pub unsafe fn da_obj_iggy_sled_execute_state_move(owner: usize) {
    vmethod0(owner + DaObjIggySled::OFFSET_MODEL, 0x1C);

    let source = DaObjIggySled::at(owner as usize).unk_6d8() as usize;
    let engaged = RecDaObjIggySledUnk6d8::at(source).unk_790();
    if engaged == 0 {
        DaObjIggySled::at(owner as usize).set_unk_6fc(0);
        return;
    }

    let mode = RecDaObjIggySledUnk6d8::at(source).unk_6dc();
    let sample_scale = platform::read_f32(crate::platform::rel(0x807C_C8D8));

    // observed: `local_30[4]`, `local_20` and `local_1c` are contiguous, so the
    // C's six possible indices cover the pairs (x0,x1) and (x2,x3) plus their
    // two midpoints.
    // observed: they sit at `r1+0x30` and `lfsx f1,r5,r0` reads
    // `r1 + 0x30 + (+0x6F0) * 4` with no bounds check.
    let mut samples = crate::platform::GuestLocal::at_frame(0x30, [0f32; 6]);
    samples[0] = DaObjIggySled::at(owner as usize).unk_6c0();
    samples[1] = (DaObjIggySled::at(owner as usize).unk_6c0()
        + DaObjIggySled::at(owner as usize).unk_6c4())
        * sample_scale;
    samples[2] = DaObjIggySled::at(owner as usize).unk_6c4();
    samples[3] = DaObjIggySled::at(owner as usize).unk_6c8();
    samples[4] = (DaObjIggySled::at(owner as usize).unk_6c8()
        + DaObjIggySled::at(owner as usize).unk_6cc())
        * sample_scale;
    samples[5] = DaObjIggySled::at(owner as usize).unk_6cc();

    let slot = RecDaObjIggySledUnk6d8::at(source)
        .unk_6e0()
        .wrapping_add(mode.wrapping_mul(2))
        .wrapping_add(5)
        % 6;
    let mut switched = false;
    let current_slot = DaObjIggySled::at(owner as usize).unk_6f0() as i32;

    if mode == 0 && (slot == current_slot.wrapping_add(1) || slot == current_slot.wrapping_sub(5)) {
        DaObjIggySled::at(owner as usize).set_unk_6f0((slot) as u32);
        switched = true;
        DaObjIggySled::at(owner as usize).set_unk_6f4(0);
    } else if mode == 1
        && (slot == current_slot.wrapping_sub(1) || slot == current_slot.wrapping_add(5))
    {
        DaObjIggySled::at(owner as usize).set_unk_6f0((slot) as u32);
        switched = true;
        DaObjIggySled::at(owner as usize).set_unk_6f4(1);
    }

    let index = DaObjIggySled::at(owner as usize).unk_6f0();
    let sample = platform::read_f32((samples.as_ptr() as u32).wrapping_add(index << 2) as usize);
    let target = crate::platform::GuestLocal::at_frame_unwritten(0x20, [0f32; 3]);
    call_f32x2_u32x2(
        ptr_at((DaObjIggySled::at(owner).unk_6ac() as usize) + 0x18),
        sample,
        DBaseActor::at(owner as usize).pos().z(),
        target.as_mut_ptr() as u32,
        (owner + DaObjIggySled::OFFSET_UNK_6AC) as u32,
    );

    let difference = crate::platform::GuestLocal::at_frame(
        0x14,
        [
            target[0] - DBaseActor::at(owner as usize).pos().x(),
            target[1] - DBaseActor::at(owner as usize).pos().y(),
            target[2] - DBaseActor::at(owner as usize).pos().z(),
        ],
    );
    let mut length = call_f32_1(0x801C_14C0, difference.as_ptr() as u32);
    length = (length / platform::read_f32(crate::platform::rel(0x807C_C8DC)))
        * platform::read_f32(crate::platform::rel(0x807C_C874));
    let limit = platform::read_f32(crate::platform::rel(0x807C_C87C));
    if limit < length {
        length = limit;
    }

    // observed: `CONCAT44(0x43300000, x ^ 0x80000000)` minus the double at
    // `0x807CC8F0` is the compiler's signed-integer-to-float conversion.
    let converted = f64::from_bits(
        0x4330_0000_0000_0000
            | ((DaObjIggySled::at(owner as usize).unk_6f4() ^ 0x8000_0000) as u64),
    ) - read_f64(crate::platform::rel(0x807C_C8F0));
    let bias = read_f64(crate::platform::rel(0x807C_C8E0))
        - (platform::read_f32(crate::platform::rel(0x807C_C8E8)) * (converted as f32)) as f64;

    let step = (length as f64 * bias) as f32;
    DaObjIggySled::at(owner as usize).set_unk_6e0(step);
    DaObjIggySled::at(owner as usize)
        .set_unk_6dc(DaObjIggySled::at(owner as usize).unk_6dc() + step);

    // observed: slot `+0x1C` (`0x800E35C0`) wraps its `f1` argument into
    // `[0, *(this + 0x24))` and returns it, so the advanced angle is an
    // argument as well as the result.
    let normalise = crate::platform::guest_fn!(
        ptr_at((DaObjIggySled::at(owner).unk_6ac() as usize) + 0x1C),
        fn(u32, f32) -> f32
    );
    let angle = normalise(
        (owner + DaObjIggySled::OFFSET_UNK_6AC) as u32,
        DaObjIggySled::at(owner).unk_6dc(),
    );
    DaObjIggySled::at(owner as usize).set_unk_6dc(angle);

    let anchor = crate::platform::GuestLocal::at_frame_unwritten(8, [0f32; 3]);
    call_f32x2_u32x2(
        ptr_at((DaObjIggySled::at(owner).unk_6ac() as usize) + 0x18),
        angle,
        platform::read_f32(crate::platform::rel(0x807C_C8D4)),
        anchor.as_mut_ptr() as u32,
        (owner + DaObjIggySled::OFFSET_UNK_6AC) as u32,
    );
    DaObjIggySled::at(owner as usize).set_unk_6e4(anchor[0].to_bits());
    DaObjIggySled::at(owner as usize).set_unk_6e8(anchor[1].to_bits());
    DaObjIggySled::at(owner as usize).set_unk_6ec(anchor[2].to_bits());

    let just_engaged = DaObjIggySled::at(owner as usize).unk_6fc() == 0 && engaged != 0 && switched;
    DaObjIggySled::at(owner as usize).set_unk_6f8(just_engaged as u8);
    if just_engaged {
        platform::call1(crate::platform::rel(0x8070_A570usize), owner as u32);
    }

    let signed_limit = platform::read_f32(crate::platform::rel(0x807C_C88C));
    let scale = platform::read_f32(crate::platform::rel(0x807C_C888));
    DaObjIggySled::at(owner as usize).set_unk_6fc(engaged);

    let slope = -DaObjIggySled::at(owner as usize).unk_6e0() * scale;
    // bge and ble both skip the clamp on unordered input.
    let delta = if slope < -signed_limit {
        -signed_limit
    } else if slope > signed_limit {
        signed_limit
    } else {
        slope
    };
    DaObjIggySled::at(owner as usize)
        .set_unk_700(DaObjIggySled::at(owner as usize).unk_700() + delta);
}

/// Releases the sled animation and clears the transient state words.
///
/// # Original
/// - Ghidra: `FUN_8070aab0` at `0x8070AAB0` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070aab0_FUN_8070aab0.c`
///
/// # Arguments
/// * `owner` - live sled actor; animation block `+0x5BC`, state words at
///   `+0xE8..+0x114`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8007F950` and writes five words from the `.sdata` constants
/// `0x807CC89C`, `0x807CC890`, `0x807CC8B4` and `0x807CC8F8`.
///
/// # Safety
/// `owner` must be live and `+0x5BC` an initialised animation block.
///
/// # Confidence
/// high - the call and all five stores are literal.
pub unsafe fn da_obj_iggy_sled_initialize_state_die_fall(owner: usize) {
    abi_call1!(0x8007_F950, owner + DaObjIggySled::OFFSET_BG_COLLISION);
    let zero = platform::read_u32(crate::platform::rel(0x807C_C89C));
    let value = platform::read_u32(crate::platform::rel(0x807C_C890));
    let limit = platform::read_u32(crate::platform::rel(0x807C_C8B4));

    DBaseActor::at(owner as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_C8F8))));
    DBaseActor::at(owner as usize).speed().set_x(f32::from_bits(zero));
    DBaseActor::at(owner as usize).speed().set_y(f32::from_bits(value));
    DBaseActor::at(owner as usize).speed().set_z(f32::from_bits(zero));
    DBaseActor::at(owner as usize).speed_target().set_y(f32::from_bits(limit));
}

/// Constructs the large actor: vtable, six embedded members, tail record.
///
/// # Original
/// - Ghidra: `FUN_80709ec0` at `0x80709EC0` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80709ec0_FUN_80709ec0.c`
///
/// # Arguments
/// * `this` - freshly allocated object (at least `+0x824` bytes).
///
/// # Returns
/// `this`, as the C does.
///
/// # Side effects
/// Calls the base constructor `0x80094E80` and five member constructors, and
/// installs vtables `0x80805210`, `0x807E3E98`, `0x80805490`, `0x807E2740`.
///
/// # Safety
/// `this` must be writable for the full extent and zero-initialised.
///
/// # Confidence
/// high - every `lis`/`addi` pair and every member offset is explicit; the
/// `0x807E2740` store after `0x802D7AA0(this+0x70C)` overwrites that record's
/// own vtable, which is reproduced in order.
pub unsafe fn da_obj_iggy_sled_da_obj_iggy_sled_c(this: usize) -> usize {
    // observed: `0x80094E80` is the shared actor base constructor; Ghidra
    // loses its `this` argument, so it is passed explicitly.
    abi_call1!(0x8009_4E80, this);
    platform::write_u32(this + DActor::OFFSET_VPTR, crate::platform::rel(0x8080_5210));
    abi_call1!(0x8006_9020, this + DaObjIggySled::OFFSET_ALLOCATOR);
    DaObjIggySled::at(this as usize).set_res_file(0);
    abi_call1!(0x8016_9CD0, this + DaObjIggySled::OFFSET_MODEL);
    abi_call1!(0x8016_8D10, this + DaObjIggySled::OFFSET_CHR_ANIM);
    DaObjIggySled::at(this as usize).set_chr_anim(crate::platform::rel(0x807E_3E98));
    abi_call1!(0x8007_F7A0, this + DaObjIggySled::OFFSET_BG_COLLISION);
    abi_call1!(0x800E_3280, this + DaObjIggySled::OFFSET_UNK_6AC);
    DaObjIggySled::at(this as usize).set_unk_704(crate::platform::rel(0x8080_5490));
    DaObjIggySled::at(this as usize).set_unk_708(this as u32);
    abi_call1!(0x802D_7AA0, this + DaObjIggySled::OFFSET_EFFECT);
    DaObjIggySled::at(this as usize).set_unk_820(0);
    DaObjIggySled::at(this as usize).set_effect(crate::platform::rel(0x807E_2740));
    this
}


/// Destroys one sled actor and optionally frees it.
///
/// Releases the sound interface `+0x70C`, the animation block `+0x5BC`, the clip
/// `+0x584`, the holder `+0x544`, the sub-object `+0x524` and the actor base,
/// then frees the storage when `free > 0`.
///
/// # Original
/// - Ghidra: `FUN_8070ac80` at `0x8070AC80` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070ac80_FUN_8070ac80.c`
///
/// # Arguments
/// * `owner` - actor pointer; may be null.
/// * `free` - positive to release the object storage.
///
/// # Returns
/// `owner`, unchanged.
///
/// # Side effects
/// Runs six releases and possibly frees the object.
///
/// # Safety
/// `owner` must be null or a fully constructed sled actor.
///
/// # Confidence
/// high - every receiver, constant and guard is literal; the `owner + 0xNN != 0`
/// tests are address tests the C keeps and are preserved.
pub unsafe fn da_obj_iggy_sled_destruct(owner: usize, free: i32) -> usize {
    if owner != 0 {
        if (owner as u32).wrapping_add(0x70C) != 0 {
            abi_call2!(0x802D_7B20, owner + DaObjIggySled::OFFSET_EFFECT, 0);
        }
        abi_call2!(
            0x8007_F810,
            owner + DaObjIggySled::OFFSET_BG_COLLISION,
            0xFFFF_FFFF
        );
        if (owner as u32).wrapping_add(0x584) != 0 {
            abi_call2!(0x8016_8D80, owner + DaObjIggySled::OFFSET_CHR_ANIM, 0);
        }
        abi_call2!(
            0x8016_9D20,
            owner + DaObjIggySled::OFFSET_MODEL,
            0xFFFF_FFFF
        );
        abi_call2!(
            0x8006_9060,
            owner + DaObjIggySled::OFFSET_ALLOCATOR,
            0xFFFF_FFFF
        );
        abi_call2!(0x8009_5130, owner, 0);
        if 0 < free {
            abi_call1!(0x8016_2920, owner);
        }
    }
    owner
}

/// Destroys a sub-object of the sled family and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_8070af20` at `0x8070AF20` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070af20_FUN_8070af20.c`
///
/// # Arguments
/// * `object` - object pointer; may be null.
/// * `free` - positive to release the object storage.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800` and, for `free > 0`, `0x802B9280`.
///
/// # Safety
/// `object` must be null or a live object.
///
/// # Confidence
/// high - the short-circuit comma expression, the release call and the signed
/// test are literal.
pub unsafe fn destroy_sub_object_8070af20(object: usize, free: i32) -> usize {
    if object != 0 {
        // observed: the C's comma expression calls the release unconditionally
        // and only frees when `free > 0`.
        abi_call2!(0x8015_F800, object, 0);
        if 0 < free {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Allocates `0x828` bytes and runs the constructor at `0x80709EC0`.
///
/// # Original
/// - Ghidra: `FUN_80709e90` at `0x80709E90` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80709e90_FUN_80709e90.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the allocated object is not returned.
///
/// # Side effects
/// Calls `0x801628C0(0x828)` and, when the result is non-null, calls
/// `0x80709EC0` with the new object in `r3`.
///
/// # Safety
/// Must run on the target allocator, and `0x80709EC0` must accept the
/// `0x828`-byte layout.
///
/// # Confidence
/// high - the size literal, the allocator call, the null test and the
/// constructor call are literal; the constructor itself stays address-only.
pub unsafe fn da_obj_iggy_sled_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x828) as usize;
    if object == 0 {

        return 0;

    }

    abi_call1!(crate::platform::rel(0x8070_9EC0), object) as usize
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8070b040` at `0x8070B040` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070b040_FUN_8070b040.c`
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
/// - Ghidra: `FUN_8070b040` at `0x8070B040` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070b040_FUN_8070b040.c`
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
pub unsafe fn call_interface_slot_18_8070b040(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8070b070` at `0x8070B070` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070b070_FUN_8070b070.c`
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
/// - Ghidra: `FUN_8070b070` at `0x8070B070` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070b070_FUN_8070b070.c`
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
pub unsafe fn call_interface_slot_24_8070b070(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
