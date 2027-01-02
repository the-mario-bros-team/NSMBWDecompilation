//! `daPeachForAirshipDemo_c`: 25 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec80722180Owner, Rec80722700Object, RecResultOf8023b200PeachForAirshipDemo};
use crate::game::layouts::{DActor, DBaseActor, DaPeachForAirshipDemo};
use crate::game::bases::*;


/// Constructs the `daPeachCastleSequenceMgrObj_c` manager in place.
///
/// Installs the class vtable `0x8080A270` at `+0x60` and later replaces it
/// with `0x8080A518`; installs a self pointer at `+0x648`, initialises the
/// motion holder at `+0x524`, the sub-objects at `+0x544`, `+0x584` and
/// `+0x5CC`, and finally calls `0x80721790`.
///
/// # Original
/// `FUN_80721030`, `0x80721030`, 204 bytes,
/// `work/ghidra/rel-d_basesNP/export/80721030_FUN_80721030.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - pre-allocated manager object.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Writes many fields and calls the base constructor `0x80094E80` (Ghidra
/// drops its `this` argument) plus `0x80721790`.
///
/// # Safety
/// `actor` must point to at least the fields written here, and the called
/// constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class name is `// inferred:` from the
/// adjacent state table.
pub unsafe fn da_peach_for_airship_demo_da_peach_for_airship_demo_c(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x80094E80.
    abi_call1!(0x8009_4E80, actor);
    platform::write_u32(actor + DaPeachForAirshipDemo::OFFSET_VPTR, crate::platform::rel(0x8080_A270));
    abi_call1!(0x8006_9020, actor + DaPeachForAirshipDemo::OFFSET_ALLOCATOR_524);
    DaPeachForAirshipDemo::at(actor).set_res_file(0);
    // unknown: 0x80169CD0 initialises an embedded motion sub-object.
    abi_call1!(0x8016_9CD0, actor + DaPeachForAirshipDemo::OFFSET_MODEL);
    abi_call1!(0x8016_8D10, actor + DaPeachForAirshipDemo::OFFSET_CHR_ANIM);
    DaPeachForAirshipDemo::at(actor).set_chr_anim(crate::platform::rel(0x807E_3E98));
    DaPeachForAirshipDemo::at(actor).set_unk_5bc(0);
    DaPeachForAirshipDemo::at(actor).set_tex_pat_anim(0x8032_95D8);
    DaPeachForAirshipDemo::at(actor).set_unk_5c4(0);
    DaPeachForAirshipDemo::at(actor).set_unk_5c8(0);
    abi_call1!(0x8016_A5E0, actor + DaPeachForAirshipDemo::OFFSET_ALLOCATOR_5CC);
    DaPeachForAirshipDemo::at(actor).set_tex_pat_anim(0x8032_9548);
    DaPeachForAirshipDemo::at(actor).set_unk_5e8(0);
    DaPeachForAirshipDemo::at(actor).set_aim_target(0);
    DaPeachForAirshipDemo::at(actor).set_carry_target(0);
    DaPeachForAirshipDemo::at(actor).set_unk_644(crate::platform::rel(0x8080_A518));
    DaPeachForAirshipDemo::at(actor).set_self_ref(actor as u32);
    // unknown: 0x80721790 is the untranslated late-init routine for this class.
    abi_call1!(crate::platform::rel(0x8072_1790), actor);
    actor
}

// ---------------------------------------------------------------------------
// Wave 54: `ship_kyoro` actor (`0x80721030` constructor, methods to 0x80722110)
// ---------------------------------------------------------------------------

/// Destroys the `ship_kyoro` actor and every inline model helper it owns.
///
/// # Original
/// - Ghidra: `FUN_80721140` at `0x80721140` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80721140_FUN_80721140.c`
///
/// # Arguments
/// * `this` - actor built by [`da_peach_for_airship_demo_da_peach_for_airship_demo_c`]; clip holder `+0x5C0`,
///   animation `+0x584`, model `+0x544`, accessor `+0x524`.
/// * `free` - positive when the actor storage should be released.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Detaches the clip (`0x80166A70`), animation (`0x80168D80`) and model
/// (`0x80169D20`) helpers, then runs the interface destructor `0x80069060` and
/// the actor destructor `0x80095130`. With `free > 0`, `0x80162920(this)`
/// releases the block.
///
/// # Safety
/// The actor and its three inline helpers must be fully constructed.
///
/// # Confidence
/// high - every offset and callee is literal; the `this + 0x584 != 0` guard is
/// reproduced verbatim even though a nonzero offset always satisfies it.
pub unsafe fn da_peach_for_airship_demo_destruct(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(
            0x8016_6A70,
            this + DaPeachForAirshipDemo::OFFSET_TEX_PAT_ANIM,
            0xFFFF_FFFF
        );
        if (this as u32).wrapping_add(0x584) != 0 {
            abi_call2!(
                0x8016_8D80,
                this + DaPeachForAirshipDemo::OFFSET_CHR_ANIM,
                0
            );
        }
        abi_call2!(
            0x8016_9D20,
            this + DaPeachForAirshipDemo::OFFSET_MODEL,
            0xFFFF_FFFF
        );
        abi_call2!(
            0x8006_9060,
            this + DaPeachForAirshipDemo::OFFSET_ALLOCATOR_524,
            0xFFFF_FFFF
        );
        abi_call2!(0x8009_5130, this, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, this);
        }
    }
    this
}

/// Writes the `ship_kyoro` model transform from the actor position and angles.
///
/// # Original
/// - Ghidra: `FUN_807215e0` at `0x807215e0` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807215e0_FUN_807215e0.c`
///
/// # Arguments
/// * `this` - actor; position `+0xAC..+0xB4`, angles `+0x100..+0x104`,
///   matrix `+0x7C`, model `+0x544`, model transform block `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the matrix with `0x801C0BD0`, sets the three rotation components with
/// `0x8016EEF0`/`0x8016ECB0`/`0x8016EDD0`, then hands the matrix to the model
/// holder through `0x8016A170`, `0x8016A150` and `0x8016A1A0`.
///
/// # Safety
/// `this` must be live and `+0x544` must hold a constructed model.
///
/// # Confidence
/// high - the float loads and every call argument are literal; the `(double)`
/// casts are Ghidra's rendering of single-precision arguments.
pub unsafe fn update_model_matrix_807215e0(this: usize) {
    let position = [
        DBaseActor::at(this as usize).pos().x(),
        DBaseActor::at(this as usize).pos().y(),
        DBaseActor::at(this as usize).pos().z(),
    ];
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (this + DBaseActor::OFFSET_MATRIX) as u32,
    );

    let mut angle_z = crate::platform::GuestLocal::new( [(DBaseActor::at(this as usize).angle().z() as u16)]);
    abi_call2!(0x8016_EEF0, this + DBaseActor::OFFSET_MATRIX, angle_z.as_mut_ptr() as u32);
    let mut angle_x = crate::platform::GuestLocal::new( [(DBaseActor::at(this as usize).angle().x() as u16)]);
    abi_call2!(0x8016_ECB0, this + DBaseActor::OFFSET_MATRIX, angle_x.as_mut_ptr() as u32);
    let mut angle_y = crate::platform::GuestLocal::new( [(DBaseActor::at(this as usize).angle().y() as u16)]);
    abi_call2!(0x8016_EDD0, this + DBaseActor::OFFSET_MATRIX, angle_y.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, this + DaPeachForAirshipDemo::OFFSET_MODEL, this + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, this + DaPeachForAirshipDemo::OFFSET_MODEL, this + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, this + DaPeachForAirshipDemo::OFFSET_MODEL, 0);
}

/// Scales a virtual angle by the per-face byte table at `0x8042C1A0`.
///
/// # Original
/// - Ghidra: `FUN_807216e0` at `0x807216e0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807216e0_FUN_807216e0.c`
///
/// # Arguments
/// * `this` - actor; vtable `+0x60`, face/direction byte `+0x348`.
///
/// # Returns
/// The virtual angle (signed 16-bit) multiplied by the signed table byte and
/// truncated back to 16 bits.
///
/// # Side effects
/// One virtual call (`+0x298`); no memory writes.
///
/// # Safety
/// `this` must be live and its vtable slot `+0x298` must be callable.
///
/// # Confidence
/// medium - the arithmetic and table address are literal, but the export passes
/// no explicit receiver to the virtual slot, so the receiver is `// inferred:`
/// from the vtable load at `+0x60`.
pub unsafe fn scale_angle_by_facing_807216e0(this: usize) -> i32 {
    // inferred: Ghidra prints no argument; the vtable load proves the receiver.
    let angle = actor_method0(this, 0x298) as u16 as i16 as i32;
    let face = DActor::at(this as usize).facing() as usize;
    let scale = platform::read_u8(0x8042_C1A0 + face) as i8 as i32;
    (scale * angle) as i16 as i32
}

/// Clears the six aim halfwords at `+0x604..+0x60E`.
///
/// # Original
/// - Ghidra: `FUN_80721790` at `0x80721790` (32 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80721790_FUN_80721790.c`
///
/// # Arguments
/// * `this` - actor whose aim state is reset.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes zero to the six halfwords `+0x604`, `+0x606`, `+0x608`, `+0x60A`,
/// `+0x60C` and `+0x60E`. The constructor [`da_peach_for_airship_demo_da_peach_for_airship_demo_c`] calls this.
///
/// # Safety
/// `this` must be live for `+0x604..+0x610`.
///
/// # Confidence
/// high - the six stores are literal.
pub unsafe fn clear_halfwords_604_to_60e_80721790(this: usize) {
    for index in 0..6usize {
        platform::write_u16(this + DaPeachForAirshipDemo::OFFSET_UNK_604 + index * 2, 0);
    }
}

/// Steps the two aim angles toward their targets.
///
/// # Original
/// - Ghidra: `FUN_807217b0` at `0x807217b0` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807217b0_FUN_807217b0.c`
///
/// # Arguments
/// * `this` - actor; current angles `+0x60C`/`+0x60E`, targets `+0x606`/`+0x608`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8015F4F0` twice: `+0x606` toward `+0x60C` by `0x400` per frame and
/// `+0x608` toward `+0x60E` by `0x200` per frame.
///
/// # Safety
/// `this` must be live for `+0x606..+0x610`.
///
/// # Confidence
/// medium - the two calls, offsets and steps are literal; the callee role is
/// `// inferred:` as a bounded angle approach from its use here and in the
/// translated jump-state bodies.
pub unsafe fn step_aim_angles_807217b0(this: usize) {
    let target_y = DaPeachForAirshipDemo::at(this).aim_yaw_target() as i32 as u32;
    abi_call3!(0x8015_F4F0, this + DaPeachForAirshipDemo::OFFSET_AIM_YAW, target_y, 0x400);
    let target_x = DaPeachForAirshipDemo::at(this).aim_pitch_target() as i32 as u32;
    abi_call3!(0x8015_F4F0, this + DaPeachForAirshipDemo::OFFSET_AIM_PITCH, target_x, 0x200);
}

/// Copies the named `face_1` bone transform into the aim block.
///
/// # Original
/// - Ghidra: `FUN_807219f0` at `0x807219f0` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807219f0_FUN_807219f0.c`
///
/// # Arguments
/// * `this` - actor; model `+0x544`, position copy `+0x610`, aim vector
///   `+0x61C..+0x624`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Looks `s_face_1_8080a238` up in the model, asks `0x80168180` for its
/// transform, extracts the translation into `+0x610` with `0x8016F130`, copies
/// it to `+0x61C..+0x624`, and renormalises it with `0x80170980`.
///
/// # Safety
/// `this` must be live and its model must expose the animation interface.
///
/// # Confidence
/// high - the pane name, every offset and all four callees are literal.
pub unsafe fn copy_face_bone_transform_807219f0(this: usize) {
    let mut handle = crate::platform::GuestLocal::new( [abi_call1!(0x8016_8400, this + DaPeachForAirshipDemo::OFFSET_MODEL)]);
    let bone = abi_call2!(0x8023_B200, handle.as_mut_ptr() as u32, crate::platform::rel(0x8080_A238u32));
    let value = if bone == 0 {
        0
    } else {
        RecResultOf8023b200PeachForAirshipDemo::at(bone as usize).unk_c()
    };

    // observed: the export sizes the matrix block by the four `f32` slots it
    // reads at -0x38/-0x28/-0x18, i.e. the first column of a 4x4 matrix.
    let mut matrix = crate::platform::GuestLocal::at_frame_unwritten(0x18, [0u32; 12]);
    abi_call3!(0x8016_8180, this + DaPeachForAirshipDemo::OFFSET_MODEL, value, matrix.as_mut_ptr() as u32);
    abi_call2!(0x8016_F130, matrix.as_mut_ptr() as u32, this + DaPeachForAirshipDemo::OFFSET_NODE_POS_X);
    // observed: `+0x61C..+0x624` take the matrix's first column (r1+0x18,
    // +0x28, +0x38) after 0x8016F130, not the `+0x610` vector.
    // observed: the column is also stored to the stack copy at r1+0xC..0x14.
    let column = crate::platform::GuestLocal::at_frame(0xC, [matrix[0], matrix[4], matrix[8]]);
    let _ = column.as_ptr();
    DaPeachForAirshipDemo::at(this).set_node_axis_x(f32::from_bits(matrix[0]));
    DaPeachForAirshipDemo::at(this).set_node_axis_y(f32::from_bits(matrix[4]));
    DaPeachForAirshipDemo::at(this).set_node_axis_z(f32::from_bits(matrix[8]));
    abi_call1!(0x8017_0980, this + DaPeachForAirshipDemo::OFFSET_NODE_AXIS_X);
}

/// Plays the lock-on cue when the aim flag rises while the target is a `0x138`.
///
/// # Original
/// - Ghidra: `FUN_80721a90` at `0x80721a90` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80721a90_FUN_80721a90.c`
///
/// # Arguments
/// * `this` - actor; target pointer `+0x638`, aim flags `+0x634`/`+0x635`,
///   position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the target is present, its type word `+8` is `0x138`, and `+0x634` rose
/// while `+0x635` stays clear, converts the position with `0x8006A4B0` and plays
/// sound `0x444` through the manager at `0x80429D60`.
///
/// # Safety
/// `this` and the target (when non-zero) must be live.
///
/// # Confidence
/// high - the type constant, flags and sound id are literal.
pub unsafe fn play_sound_444_on_target_in_window_80721a90(this: usize) {
    let target = DaPeachForAirshipDemo::at(this).aim_target() as usize;
    if target != 0 && platform::read_u16(target + 8) == 0x138 {
        let newly_aimed =
            DaPeachForAirshipDemo::at(this).in_window() != 0 && DaPeachForAirshipDemo::at(this).prev_in_window() == 0;
        if newly_aimed {
            let mut sample = crate::platform::GuestLocal::new( [0u32; 5]);
            let position = crate::platform::GuestLocal::new( [
                DBaseActor::at(this as usize).pos().x(),
                DBaseActor::at(this as usize).pos().y(),
                DBaseActor::at(this as usize).pos().z(),
            ]);
            abi_call2!(
                0x8006_A4B0,
                sample.as_mut_ptr() as u32,
                position.as_ptr() as u32
            );
            abi_call4!(
                0x8019_8C30,
                platform::read_u32(0x8042_9D60),
                0x444,
                sample.as_ptr() as u32,
                0
            );
        }
    }
}

/// Starts the `ship_kyoro` animation and binds the `ship_kyoro` bone.
///
/// # Original
/// - Ghidra: `FUN_80721b20` at `0x80721b20` (296 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80721b20_FUN_80721b20.c`
///
/// # Arguments
/// * `this` - actor; scale `+0xE8`/`+0xEC`, face byte `+0x348`, model `+0x544`,
///   animation `+0x584`, clip `+0x5C0`, bone id `+0x5BC`, yaw `+0x102`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Seeds the scale from `0x807CD130`, computes the face byte with `0x80096240`,
/// binds `s_ship_kyoro_8080a22c` through `0x8023A0B0`/`0x8023A200`, starts the
/// clip with `0x801651F0`, sets rates with `0x80169F80`, `0x80168FE0` and
/// `0x801680E0`, attaches the clip (`0x80166BD0`) and zeroes the yaw.
///
/// # Safety
/// `this` and its model/animation helpers must be constructed.
///
/// # Confidence
/// high - the string, every offset and all callees are literal.
pub unsafe fn da_peach_for_airship_demo_initialize_state_demo_wait(this: usize) {
    DBaseActor::at(this as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_D13C))));
    let scale = platform::read_f32(crate::platform::rel(0x807C_D130));
    DBaseActor::at(this as usize).speed().set_x(scale);
    DBaseActor::at(this as usize).speed().set_y(scale);
    let face = abi_call2!(0x8009_6240, this, this + DBaseActor::OFFSET_POS) as u8;
    DActor::at(this as usize).set_facing(face);

    let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, this + DaPeachForAirshipDemo::OFFSET_RES_FILE, crate::platform::rel(0x8080_A22Cu32))]);
    abi_call4!(0x8016_51F0, this + DaPeachForAirshipDemo::OFFSET_CHR_ANIM, this + DaPeachForAirshipDemo::OFFSET_MODEL, clip.as_mut_ptr() as u32, 0);
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_D130)),
        (this + DaPeachForAirshipDemo::OFFSET_MODEL) as u32,
        (this + DaPeachForAirshipDemo::OFFSET_CHR_ANIM) as u32,
    );
    call_f32_u32(0x8016_8FE0, platform::read_f32(crate::platform::rel(0x807C_D0F4)), (this + DaPeachForAirshipDemo::OFFSET_CHR_ANIM) as u32);
    call_f32_u32(0x8016_80E0, platform::read_f32(crate::platform::rel(0x807C_D12C)), (this + DaPeachForAirshipDemo::OFFSET_CHR_ANIM) as u32);

    let mut bone = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A200, this + DaPeachForAirshipDemo::OFFSET_RES_FILE, crate::platform::rel(0x8080_A22Cu32))]);
    DaPeachForAirshipDemo::at(this).set_unk_5bc(bone[0]);
    abi_call5!(
        0x8016_6BD0,
        this + DaPeachForAirshipDemo::OFFSET_TEX_PAT_ANIM,
        this + DaPeachForAirshipDemo::OFFSET_MODEL,
        bone.as_mut_ptr() as u32,
        0,
        0
    );
    vmethod1(this + DaPeachForAirshipDemo::OFFSET_MODEL, 0x18, (this + DaPeachForAirshipDemo::OFFSET_TEX_PAT_ANIM) as u32);
    call_f32_u32x2(
        0x8016_6EF0,
        platform::read_f32(crate::platform::rel(0x807C_D0F4)),
        (this + DaPeachForAirshipDemo::OFFSET_TEX_PAT_ANIM) as u32,
        0,
    );
    call_f32_u32x2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x807C_D12C)),
        (this + DaPeachForAirshipDemo::OFFSET_TEX_PAT_ANIM) as u32,
        0,
    );
    DBaseActor::at(this as usize).angle().set_y((0) as i16);
}

/// Starts the `ship_find` animation and clears the found flag.
///
/// # Original
/// - Ghidra: `FUN_80721d10` at `0x80721d10` (244 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80721d10_FUN_80721d10.c`
///
/// # Arguments
/// * `this` - actor; face byte `+0x348`, model `+0x544`, animation `+0x584`,
///   clip `+0x5C0`, bone id `+0x5BC`, found flag `+0x640`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Recomputes the face byte, binds `s_ship_find_8080a240` with one clip entry,
/// sets the animation rate and attaches the clip. Finally clears `+0x640`.
///
/// # Safety
/// `this` and its model/animation helpers must be constructed.
///
/// # Confidence
/// high - the string, offsets and calls are literal.
pub unsafe fn da_peach_for_airship_demo_initialize_state_demo_find(this: usize) {
    DBaseActor::at(this as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_D13C))));
    let face = abi_call2!(0x8009_6240, this, this + DBaseActor::OFFSET_POS) as u8;
    DActor::at(this as usize).set_facing(face);

    let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, this + DaPeachForAirshipDemo::OFFSET_RES_FILE, crate::platform::rel(0x8080_A240u32))]);
    abi_call4!(0x8016_51F0, this + DaPeachForAirshipDemo::OFFSET_CHR_ANIM, this + DaPeachForAirshipDemo::OFFSET_MODEL, clip.as_mut_ptr() as u32, 1);
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_D130)),
        (this + DaPeachForAirshipDemo::OFFSET_MODEL) as u32,
        (this + DaPeachForAirshipDemo::OFFSET_CHR_ANIM) as u32,
    );
    call_f32_u32(0x8016_80E0, platform::read_f32(crate::platform::rel(0x807C_D12C)), (this + DaPeachForAirshipDemo::OFFSET_CHR_ANIM) as u32);

    let mut bone = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A200, this + DaPeachForAirshipDemo::OFFSET_RES_FILE, crate::platform::rel(0x8080_A240u32))]);
    DaPeachForAirshipDemo::at(this).set_unk_5bc(bone[0]);
    abi_call5!(
        0x8016_6BD0,
        this + DaPeachForAirshipDemo::OFFSET_TEX_PAT_ANIM,
        this + DaPeachForAirshipDemo::OFFSET_MODEL,
        bone.as_mut_ptr() as u32,
        0,
        0
    );
    vmethod1(this + DaPeachForAirshipDemo::OFFSET_MODEL, 0x18, (this + DaPeachForAirshipDemo::OFFSET_TEX_PAT_ANIM) as u32);
    call_f32_u32x2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x807C_D12C)),
        (this + DaPeachForAirshipDemo::OFFSET_TEX_PAT_ANIM) as u32,
        0,
    );
    DaPeachForAirshipDemo::at(this).set_anim_stopped(0);
}

/// Per-frame update of the `ship_find`/`ship_kyoro` actor.
///
/// # Original
/// - Ghidra: `FUN_80721e20` at `0x80721e20` (472 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80721e20_FUN_80721e20.c`
///
/// # Arguments
/// * `this` - actor; model `+0x544`, clip `+0x5C0`, animation `+0x584`,
///   owner `+0x540`, found flag `+0x640`, bone id `+0x5BC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Ticks the model and clip, refreshes the actor, snaps the vertical scale while
/// `0x80072BC0(+0x1EC)` is nonzero, plays cues `0x442`/`0x443` from the two
/// `0x801690E0` windows, and when `0x80169020(+0x584)` reports the end starts
/// `s_ship_find_wait_8080a24c`, sets `+0x640`, then runs [`play_sound_444_on_target_in_window_80721a90`] and the
/// aim clamp at `0x80721800`.
///
/// # Safety
/// `this` and every inline helper must be constructed.
///
/// # Confidence
/// high - every call, string and duration constant is literal; `0x80721800` is
/// kept as an address-only call because its own decompilation is not part of
/// this pass.
pub unsafe fn da_peach_for_airship_demo_execute_state_demo_find(this: usize) {
    vmethod0(this + DaPeachForAirshipDemo::OFFSET_MODEL, 0x1C);
    vmethod0(this + DaPeachForAirshipDemo::OFFSET_TEX_PAT_ANIM, 0x14);
    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8009_55F0, this);
    if abi_call1!(0x8007_2BC0, this + DActor::OFFSET_BC) != 0 {
        DBaseActor::at(this as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_D130)));
    }

    if DaPeachForAirshipDemo::at(this).anim_stopped() == 0 {
        let mut sample = crate::platform::GuestLocal::new( [0u32; 5]);
        if call_f32_u32(
            0x8016_90E0,
            platform::read_f32(crate::platform::rel(0x807C_D140)),
            (this + DaPeachForAirshipDemo::OFFSET_CHR_ANIM) as u32,
        ) != 0
        {
            let position = crate::platform::GuestLocal::new( [
                DBaseActor::at(this as usize).pos().x(),
                DBaseActor::at(this as usize).pos().y(),
                DBaseActor::at(this as usize).pos().z(),
            ]);
            abi_call2!(
                0x8006_A4B0,
                sample.as_mut_ptr() as u32,
                position.as_ptr() as u32
            );
            abi_call4!(
                0x8019_8C30,
                platform::read_u32(0x8042_9D60),
                0x442,
                sample.as_ptr() as u32,
                0
            );
        } else if call_f32_u32(
            0x8016_90E0,
            platform::read_f32(crate::platform::rel(0x807C_D144)),
            (this + DaPeachForAirshipDemo::OFFSET_CHR_ANIM) as u32,
        ) != 0
        {
            let position = crate::platform::GuestLocal::new( [
                DBaseActor::at(this as usize).pos().x(),
                DBaseActor::at(this as usize).pos().y(),
                DBaseActor::at(this as usize).pos().z(),
            ]);
            abi_call2!(
                0x8006_A4B0,
                sample.as_mut_ptr() as u32,
                position.as_ptr() as u32
            );
            abi_call4!(
                0x8019_8C30,
                platform::read_u32(0x8042_9D60),
                0x443,
                sample.as_ptr() as u32,
                0
            );
        }
    }

    if abi_call1!(0x8016_9020, this + DaPeachForAirshipDemo::OFFSET_CHR_ANIM) != 0 {
        DaPeachForAirshipDemo::at(this).set_anim_stopped(1);
        let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, this + DaPeachForAirshipDemo::OFFSET_RES_FILE, crate::platform::rel(0x8080_A24Cu32))]);
        abi_call4!(0x8016_51F0, this + DaPeachForAirshipDemo::OFFSET_CHR_ANIM, this + DaPeachForAirshipDemo::OFFSET_MODEL, clip.as_mut_ptr() as u32, 0);
        call_f32_u32x2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x807C_D130)),
            (this + DaPeachForAirshipDemo::OFFSET_MODEL) as u32,
            (this + DaPeachForAirshipDemo::OFFSET_CHR_ANIM) as u32,
        );
        call_f32_u32(0x8016_80E0, platform::read_f32(crate::platform::rel(0x807C_D12C)), (this + DaPeachForAirshipDemo::OFFSET_CHR_ANIM) as u32);

        let mut bone = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A200, this + DaPeachForAirshipDemo::OFFSET_RES_FILE, crate::platform::rel(0x8080_A24Cu32))]);
        DaPeachForAirshipDemo::at(this).set_unk_5bc(bone[0]);
        abi_call5!(
            0x8016_6BD0,
            this + DaPeachForAirshipDemo::OFFSET_TEX_PAT_ANIM,
            this + DaPeachForAirshipDemo::OFFSET_MODEL,
            bone.as_mut_ptr() as u32,
            0,
            0
        );
        vmethod1(this + DaPeachForAirshipDemo::OFFSET_MODEL, 0x18, (this + DaPeachForAirshipDemo::OFFSET_TEX_PAT_ANIM) as u32);
        call_f32_u32x2(
            0x8016_6F10,
            platform::read_f32(crate::platform::rel(0x807C_D12C)),
            (this + DaPeachForAirshipDemo::OFFSET_TEX_PAT_ANIM) as u32,
            0,
        );
    }

    platform::in_frame(crate::platform::rel(0x8072_1A90u32), || play_sound_444_on_target_in_window_80721a90(this));
    // observed: the export calls 0x80721800 here; that body is out of scope.
    abi_call1!(crate::platform::rel(0x8072_1800), this);
}

/// Starts the `carryaway` animation and plays its two cues.
///
/// # Original
/// - Ghidra: `FUN_80722000` at `0x80722000` (244 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80722000_FUN_80722000.c`
///
/// # Arguments
/// * `this` - actor; scale `+0xE8`/`+0xEC`, face byte `+0x348`, model `+0x544`,
///   animation `+0x584`, yaw `+0x102`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Seeds both scale words from `0x807CD130`, computes the face byte, binds
/// `s_carryaway_8080a25c`, plays sound `0x59A` through `0x80429D5C` and sound
/// `0x445` through `0x80429D60`, clears the aim block with [`clear_halfwords_604_to_60e_80721790`] and
/// zeroes the yaw.
///
/// # Safety
/// `this` and its model/animation helpers must be constructed.
///
/// # Confidence
/// high - the strings, sound ids, manager globals and offsets are literal.
pub unsafe fn da_peach_for_airship_demo_initialize_state_carry_away(this: usize) {
    let scale = platform::read_f32(crate::platform::rel(0x807C_D130));
    DBaseActor::at(this as usize).speed().set_x(scale);
    DBaseActor::at(this as usize).speed().set_y(scale);
    let face = abi_call2!(0x8009_6240, this, this + DBaseActor::OFFSET_POS) as u8;
    DActor::at(this as usize).set_facing(face);

    let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, this + DaPeachForAirshipDemo::OFFSET_RES_FILE, crate::platform::rel(0x8080_A25Cu32))]);
    abi_call4!(0x8016_51F0, this + DaPeachForAirshipDemo::OFFSET_CHR_ANIM, this + DaPeachForAirshipDemo::OFFSET_MODEL, clip.as_mut_ptr() as u32, 0);
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_D130)),
        (this + DaPeachForAirshipDemo::OFFSET_MODEL) as u32,
        (this + DaPeachForAirshipDemo::OFFSET_CHR_ANIM) as u32,
    );
    call_f32_u32(0x8016_80E0, platform::read_f32(crate::platform::rel(0x807C_D12C)), (this + DaPeachForAirshipDemo::OFFSET_CHR_ANIM) as u32);

    let mut sample = crate::platform::GuestLocal::new( [0u32; 5]);
    let position = crate::platform::GuestLocal::new( [
        DBaseActor::at(this as usize).pos().x(),
        DBaseActor::at(this as usize).pos().y(),
        DBaseActor::at(this as usize).pos().z(),
    ]);
    abi_call2!(
        0x8006_A4B0,
        sample.as_mut_ptr() as u32,
        position.as_ptr() as u32
    );
    abi_call4!(
        0x8019_7F00,
        platform::read_u32(0x8042_9D5C),
        0x59A,
        sample.as_ptr() as u32,
        0
    );
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x445,
        sample.as_ptr() as u32,
        0
    );

    clear_halfwords_604_to_60e_80721790(this);
    DBaseActor::at(this as usize).angle().set_y((0) as i16);
}

/// Snaps the actor position and angles to the current target.
///
/// # Original
/// - Ghidra: `FUN_80722110` at `0x80722110` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80722110_FUN_80722110.c`
///
/// # Arguments
/// * `this` - actor; clip `+0x544`, target pointer `+0x63C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Ticks the clip (`+0x1C`), then copies the target position `+0xAC..+0xB4` and
/// the three angles `+0x100..+0x104` into this actor.
///
/// # Safety
/// `this` must be live and `+0x63C` must hold a live actor.
///
/// # Confidence
/// high - the six loads/target stores and the virtual tick are literal.
pub unsafe fn da_peach_for_airship_demo_execute_state_carry_away(this: usize) {
    vmethod0(this + DaPeachForAirshipDemo::OFFSET_MODEL, 0x1C);
    let target = DaPeachForAirshipDemo::at(this).carry_target() as usize;
    DBaseActor::at(this as usize).pos().set_x(f32::from_bits(DBaseActor::at(target).pos().x().to_bits()));
    DBaseActor::at(this as usize).pos().set_y(f32::from_bits(DBaseActor::at(target).pos().y().to_bits()));
    DBaseActor::at(this as usize).pos().set_z(f32::from_bits(DBaseActor::at(target).pos().z().to_bits()));
    DBaseActor::at(this as usize).angle().set_x(((DBaseActor::at(target).angle().x() as u16)) as i16);
    DBaseActor::at(this as usize).angle().set_y(((DBaseActor::at(target).angle().y() as u16)) as i16);
    DBaseActor::at(this as usize).angle().set_z(((DBaseActor::at(target).angle().z() as u16)) as i16);
}

/// Stores the `+0x63C` word and forwards it through slot `+0xD4`.
///
/// # Original
/// - Ghidra: `FUN_80721270` at `0x80721270` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80721270_FUN_80721270.c`
///
/// # Arguments
/// * `this` - object with the vtable at `+0x60` and the latch at `+0x63C`.
/// * `value` - word stored at `+0x63C` and then replaced in `r4` by the
///   descriptor `0x80830290`.
///
/// # Returns
/// The slot's return value; the tail `bctr` means the callee's result is the
/// caller's result.
///
/// # Side effects
/// Writes `+0x63C` and dispatches slot `+0xD4` of the `+0x60` vtable.
///
/// # Safety
/// `+0x60` must hold a live vtable with a valid `+0xD4` slot.
///
/// # Confidence
/// high - the store, the two-table load and the `bctr` are literal. The export's
/// jump-table warning is the indirect tail branch, not a real table.
pub unsafe fn set_carry_target_and_call_slot_d4_80721270(this: usize, value: u32) -> u32 {
    DaPeachForAirshipDemo::at(this).set_carry_target(value);
    actor_method1(this, 0xD4, crate::platform::rel(0x8083_0290))
}

/// Stores the `+0x638` word.
///
/// # Original
/// - Ghidra: `FUN_80721290` at `0x80721290` (8 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80721290_FUN_80721290.c`
///
/// # Arguments
/// * `this` - object with the latch at `+0x638`.
/// * `value` - word to store.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One store.
///
/// # Safety
/// `this` must point to the live object.
///
/// # Confidence
/// high - `stw` and `blr`.
pub unsafe fn set_aim_target_80721290(this: usize, value: u32) {
    DaPeachForAirshipDemo::at(this).set_aim_target(value);
}

/// Sets `+0x5B8` and starts the `+0x5C0` effect.
///
/// # Original
/// - Ghidra: `FUN_807211d0` at `0x807211D0` (24 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807211d0_FUN_807211d0.c`
///
/// # Arguments
/// * `this` - object with the flag at `+0x5B8` and the effect at `+0x5C0`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// Writes `+0x5B8 = 1` and tail-calls
/// `0x80166F40(this + 0x5C0, 1, 0)`.
///
/// # Safety
/// The effect object must be live.
///
/// # Confidence
/// high - the byte store, both literals and the tail branch are literal.
pub unsafe fn set_unk_5b8_and_set_tex_pat_play_mode_807211d0(this: usize) -> u32 {
    DaPeachForAirshipDemo::at(this).set_unk_5b8(1);
    abi_call3!(0x8016_6F40, this + DaPeachForAirshipDemo::OFFSET_TEX_PAT_ANIM, 1, 0)
}

/// Aims the ship's two attack angles at its stored target.
///
/// With a live target at `+0x638`, the body calls the target interface twice
/// (table at `target + 0x60`, slot `+0x70`) into the same stack area, subtracts
/// the ship's own `+0x610`/`+0x614` position words from the returned sample to
/// build the delta at `+0x628..+0x630`, zeroes the third component, normalises
/// the vector with `0x80170980`, and copies `+0x634` to `+0x635`. If the delta
/// lies inside the view cone (`dot >= cos(0x807CD138 * 0x807CD0F0)`) the aim
/// flag `+0x634` is set and the two angles are recomputed from
/// `0x801611C0`: the pitch at `+0x60E` is the atan2 of the vertical delta and
/// the horizontal length, clamped to `[-0x1000, 0x2000]`; the yaw at `+0x60C`
/// is the atan2 of the two horizontal deltas, clamped to the per-face window
/// read from the `0x8042C1A0` byte pair. Outside the cone `+0x634` is cleared.
///
/// # Original
/// - Ghidra: `FUN_80721800` at `0x80721800` (484 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80721800_FUN_80721800.c`
///
/// # Arguments
/// * `this` - ship actor; target `+0x638`, own position `+0x610..+0x618`,
///   forward vector `+0x61C..+0x624`, delta `+0x628..+0x630`, aim flags
///   `+0x634`/`+0x635`, yaw `+0x60C`, pitch `+0x60E`, face byte `+0x348`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the whole aim block, normalises the delta in place, and sets or clears
/// the aim flag. Two virtual calls reach the target's `+0x60` table.
///
/// # Safety
/// `this` must be a live actor and `+0x638` must be null or a live actor whose
/// `+0x60` table exposes a callable slot `+0x70`.
///
/// # Confidence
/// medium - the cone test, both atan2 arguments, the `[-0x1000, 0x2000]` pitch
/// clamp, the four-entry yaw table and every constant are literal. The two
/// target calls are `// observed:` as raw `abi_call2`s because the vtable lives
/// at `target + 0x60` and `r3` carries the sample buffer while `r4` carries the
/// target, so `vmethod*` would pass the arguments in the wrong order; the exact
/// meaning of slot `+0x70` is not recovered.
pub unsafe fn aim_angles_at_target_80721800(this: usize) {
    let target = DaPeachForAirshipDemo::at(this).aim_target() as usize;
    if target == 0 {
        return;
    }

    // observed: the export calls the slot twice, first with `r1+0x18` then with
    // `r1+0x10`; the second write overlaps the first, and only `+0x14`/`+0x18`
    // are read back afterwards. One buffer keeps that aliasing exact.
    let mut sample = crate::platform::GuestLocal::at_frame_unwritten(0x10, [0f32; 6]);
    let slot = ptr_at(ptr_at(target + 0x60) + 0x70);
    abi_call2!(slot, sample.as_mut_ptr().add(2) as u32, target as u32);
    let target = DaPeachForAirshipDemo::at(this).aim_target() as usize;
    let slot = ptr_at(ptr_at(target + 0x60) + 0x70);
    abi_call2!(slot, sample.as_mut_ptr() as u32, target as u32);

    DaPeachForAirshipDemo::at(this).set_delta_y(sample[1] - DaPeachForAirshipDemo::at(this).node_pos_y());
    DaPeachForAirshipDemo::at(this).set_delta_x(sample[2] - DaPeachForAirshipDemo::at(this).node_pos_x());
    DaPeachForAirshipDemo::at(this).set_delta_z(platform::read_f32(crate::platform::rel(0x807C_D130)));
    abi_call1!(0x8017_0980, this + DaPeachForAirshipDemo::OFFSET_DELTA_X);

    DaPeachForAirshipDemo::at(this).set_prev_in_window(DaPeachForAirshipDemo::at(this).in_window());

    // observed: `0x80237C40` is the sine/cosine helper used elsewhere in this
    // file; its single `f32` argument is the product of the two constants.
    let window = f32_of_f32(
        0x8023_7C40,
        platform::read_f32(crate::platform::rel(0x807C_D138)) * platform::read_f32(crate::platform::rel(0x807C_D0F0)),
    );

    let delta_x = DaPeachForAirshipDemo::at(this).delta_x();
    let delta_y = DaPeachForAirshipDemo::at(this).delta_y();
    let delta_z = DaPeachForAirshipDemo::at(this).delta_z();
    // observed: the accumulation order is `x*+0x61C`, then `y*+0x620`, then
    // `z*+0x624`.
    let dot = delta_x * DaPeachForAirshipDemo::at(this).node_axis_x()
        + delta_y * DaPeachForAirshipDemo::at(this).node_axis_y()
        + delta_z * DaPeachForAirshipDemo::at(this).node_axis_z();

    if dot < window {
        DaPeachForAirshipDemo::at(this).set_in_window(0);
    } else {
        DaPeachForAirshipDemo::at(this).set_in_window(1);

        // observed: `0x802BE470` is the single-precision square root helper.
        let horizontal = f32_of_f32(0x802B_E470, delta_x * delta_x + delta_z * delta_z);

        // observed: `0x801611C0` returns the 16-bit angle in `r3`; the callers
        // in this file consume it as `u16`.
        let mut pitch = (call_f32x2(0x8016_11C0, delta_y, horizontal) as u16 as i16 as i32
            - (DBaseActor::at(this as usize).angle().z() as u16) as i16 as i32)
            as i16;
        if pitch < -0x1000 {
            pitch = -0x1000;
        } else if pitch > 0x2000 {
            pitch = 0x2000;
        }
        DaPeachForAirshipDemo::at(this).set_aim_pitch_target(pitch as i16);

        let mut yaw = (call_f32x2(0x8016_11C0, delta_x, delta_z) as u16 as i16 as i32
            - (DBaseActor::at(this as usize).angle().y() as u16) as i16 as i32)
            as i16;
        // observed: the four halfwords staged on the stack are
        // `{ (i8)byte[0x8042C1A1], 0x3000, 0xD000, (i8)byte[0x8042C1A0] }`;
        // face 0 uses window `[+2]..[0]`, face 1 `[3]..[1]`.
        let offset = (DActor::at(this).facing() as u32) << 1;
        let lower = crate::platform::GuestLocal::at_frame(0xC, [
            -0x3000i16,
            platform::read_u8(0x8042_C1A0) as i8 as i16,
        ]);
        let min = platform::read_u16((lower.as_ptr() as u32).wrapping_add(offset) as usize) as i16;
        let upper = crate::platform::GuestLocal::at_frame(8, [
            platform::read_u8(0x8042_C1A1) as i8 as i16,
            0x3000i16,
        ]);
        if yaw < min {
            yaw = min;
        } else {
            let max = platform::read_u16((upper.as_ptr() as u32).wrapping_add(offset) as usize) as i16;
            yaw = yaw.min(max);
        }
        DaPeachForAirshipDemo::at(this).set_aim_yaw_target(yaw as i16);
    }
}


/// Adds a yaw offset to a transform when the model exposes `face_1` or `hair_1`.
///
/// The model's name blob is resolved through `0x8023B300` + `+8`, and the two
/// keys are tested with `0x802E1AB4`; a zero result means the part is present.
/// The yaw is `trunc((s16 angle * 90) / 16384)` degrees. The transform is
/// decomposed with `0x80241710`, the third component is adjusted by minus the
/// yaw for `face_1` and plus it for `hair_1`, and `0x80241AA0` recomposes it.
///
/// # Original
/// - Ghidra: `FUN_80722180` at `0x80722180` (296 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80722180_FUN_80722180.c`
///
/// # Arguments
/// * `this` - object whose `+4` points at a record with a signed 16-bit angle
///   at `+0x608`.
/// * `_unused` - `r4`; never read by the body.
/// * `xf` - transform object passed to the decompose/recompose pair.
/// * `model` - model object probed for the two part names.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x8023B300`, two `0x802E1AB4` probes, two transform calls and one
/// rewritten float in the 12-byte vector.
///
/// # Safety
/// `this+4`, `xf` and `model` must be live; `0x80241710` writes the vector.
///
/// # Confidence
/// medium - the probes, the integer ladder and the two transform calls are
/// literal; only the decompose/recompose contract is inferred from the
/// register pattern.
pub unsafe fn add_yaw_offset_to_joint_80722180(this: usize, _unused: u32, xf: usize, model: usize) {
    let object = abi_call2!(0x8023_B300, model, _unused) as usize;
    let offset = platform::read_u32(object + 8);
    let name = if offset == 0 {
        0
    } else {
        object + offset as usize
    };
    let face = abi_call2!(0x802E_1AB4, name, crate::platform::rel(0x8080_A238u32)) == 0;

    let offset = platform::read_u32(object + 8);
    let name = if offset == 0 {
        0
    } else {
        object + offset as usize
    };
    let hair = abi_call2!(0x802E_1AB4, name, crate::platform::rel(0x8080_A268u32)) == 0;
    if !face && !hair {
        return;
    }

    let owner = platform::read_u32(this + 4) as usize;
    let angle = Rec80722180Owner::at(owner).unk_608() as i16 as i32;
    // observed: `(s16 * 90) / 16384` with the `srawi`/`addze` truncation pair.
    let yaw = ((angle * 90) / 16384) as f32;

    let mut vector = crate::platform::GuestLocal::new( [0u32; 3]);
    // unknown: 0x80241710(xf, &mut [f32; 3]) decomposes the transform.
    abi_call2!(0x8024_1710, xf, vector.as_mut_ptr() as u32);
    let third = vector.as_mut_ptr() as usize + 8;
    if face {
        platform::write_f32(third, platform::read_f32(third) - yaw);
    }
    if hair {
        platform::write_f32(third, platform::read_f32(third) + yaw);
    }
    // unknown: 0x80241AA0(xf, &[f32; 3]) recomposes the transform.
    abi_call2!(0x8024_1AA0, xf, vector.as_ptr() as u32);
}

/// Destroys a `game::bases` object and optionally frees it.
///
/// Same 88-byte shape as [`destroy_state_object_8075a5a0`] and [`rot_barnar_destroy_bases_object`]: with a non-null
/// `this` it runs the generic sub-object destructor `0x8015F800` with a zero mode
/// word, then releases the storage through `0x802B9280` when the caller's `free`
/// flag is positive.
///
/// # Original
/// - Ghidra: `FUN_80722560` at `0x80722560` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80722560_FUN_80722560.c`
///
/// # Arguments
/// * `this` - object being destroyed, or null.
/// * `free` - positive when the caller owns the storage and wants it released.
///
/// # Returns
/// `this` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and, when `free > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object; `free` must describe the owning
/// allocator.
///
/// # Confidence
/// high - `cmpwi cr0,3,r3,0` / `beq`, `li r4,0` + `bl 0x8015F800`, the
/// `cmpwi cr0,31,r31,0` plus `ble` guard and `bl 0x802B9280` are literal.
pub unsafe fn destroy_bases_object_80722560(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Destroys a `game::bases` object and optionally frees it.
///
/// Same body as [`destroy_bases_object_80722560`] and the other registered destructors. The raw
/// words contain one extra redundant null test (`beq` on a `cr0` that is already
/// known non-zero), which the compiler emitted around the inlined base
/// destructor; it has no observable effect and is folded away here.
///
/// # Original
/// - Ghidra: `FUN_807225c0` at `0x807225C0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807225c0_FUN_807225c0.c`
///
/// # Arguments
/// * `this` - object being destroyed, or null.
/// * `free` - positive when the caller owns the storage and wants it released.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and, when `free > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object; `free` must describe the owning
/// allocator.
///
/// # Confidence
/// high - identical to `0x80722560` except for the second `bc 12,2` at
/// `0x807225E4`, which re-tests the same `cr0` and therefore always falls
/// through.
pub unsafe fn destroy_bases_object_807225c0(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Compares two `"Class:Name"` names after trimming both at the first `:`.
///
/// # Original
/// - Ghidra: `FUN_807227e0` at `0x807227E0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807227e0_FUN_807227e0.c`
///
/// # Arguments
/// * `object` - object whose vtable slot `+0x20` returns its name string.
/// * `name` - `"Class:Name"` string; only the part after `:` is compared.
///
/// # Returns
/// `true` when both trimmed names compare equal through `0x802E1AB4`.
///
/// # Side effects
/// One virtual `+0x20` call, two `0x802E1C40` scans and one `0x802E1AB4`
/// compare.
///
/// # Safety
/// Both strings must be NUL-terminated and `object` must expose a readable
/// vtable slot `+0x20`.
///
/// # Confidence
/// high - the raw words are instruction-for-instruction identical to the
/// already translated [`compare_name_suffix_806b6cc0`]; only the `bl` displacements differ.
pub unsafe fn compare_object_name_807227e0(object: usize, name: usize) -> bool {
    let separator = abi_call2!(0x802E_1C40, name, 0x3A);
    let tail = if separator != 0 {
        (separator as usize) + 1
    } else {
        name
    };

    let object_name = vmethod0(object, 0x20);
    let object_separator = abi_call2!(0x802E_1C40, object_name, 0x3A);
    // observed: the raw words add one to the second lookup unconditionally,
    // even when the scan returns null.
    let object_tail = (object_separator as usize) + 1;

    abi_call2!(0x802E_1AB4, object_tail, tail) == 0
}

/// Walks the `+0x30` child chain until a child answers vtable slot `+0xC`.
///
/// Per-class copy of [`peach_castle_block_walk_child_chain`]; the byte stream at `0x80722700` is
/// identical to it (same SHA-1 over all 224 bytes), so the body and its
/// rationale are the same, including the self-recursive tail.
///
/// # Original
/// - Ghidra: `FUN_80722700` at `0x8072_2700` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80722700_FUN_80722700.c`
///
/// # Arguments
/// * `object` - head of the `+0x30` chain.
///
/// # Returns
/// The parent of the child that answered non-zero, else the walk's tail.
///
/// # Side effects
/// One virtual call per visited child.
///
/// # Safety
/// Every node must carry a vtable at `+0x00` and the chain must terminate.
///
/// # Confidence
/// high - the 224 raw bytes are identical to `0x807203D0`, and the `bl` at
/// `0x807227B8` is self-relative to `0x80722700`.
pub unsafe fn find_chain_node_80722700(mut object: usize) -> usize {
    let mut level = 0;
    while level < 5 {
        let child = Rec80722700Object::at(object).unk_30() as usize;
        if vmethod0(child, 0xC) != 0 {
            return object;
        }
        object = Rec80722700Object::at(object).unk_30() as usize;
        level += 1;
    }
    platform::in_frame(crate::platform::rel(0x8072_2700u32), || find_chain_node_80722700(object))
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_807228a0` at `0x807228A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807228a0_FUN_807228a0.c`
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
/// - Ghidra: `FUN_807228a0` at `0x807228A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807228a0_FUN_807228a0.c`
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
pub unsafe fn call_interface_slot_18_807228a0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_807228d0` at `0x807228D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807228d0_FUN_807228d0.c`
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
/// - Ghidra: `FUN_807228d0` at `0x807228D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807228d0_FUN_807228d0.c`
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
pub unsafe fn call_interface_slot_24_807228d0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_80721020` at `0x80721020` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80721020_FUN_80721020.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_80721020() -> u32 {
    0x8037_7A04
}
