//! `daRotCannon_c`: 17 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActorState, DBaseActor, DBg, DaRotCannon, FBase, SRotCannonSlotS};
use crate::game::bases::*;


/// Counts down the pedestal timer and advances the `0x80830A18` state.
///
/// # Original
/// - Ghidra: `FUN_8072ebc0` at `0x8072ebc0` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072ebc0_FUN_8072ebc0.c`
///
/// # Arguments
/// * `this` - pedestal; countdown `+0x930`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements `+0x930`, resets the scale fields through [`rot_cannon_reset_timer_scale`] when it
/// hits `3`, and when it hits `0` calls `0x8072E520` if [`rot_cannon_pedestal_in_camera_window`] reports
/// the pedestal on screen, then transitions to descriptor `0x80830A18`.
///
/// # Safety
/// `this` and its interface object must be live.
///
/// # Confidence
/// high - the three timer branches and the descriptor are literal; the
/// `0x8072E520` body is out of scope and stays an address-only call.
pub unsafe fn da_rot_cannon_execute_state_rotation_wait(this: usize) {
    if (crate::game::layouts::DaRotCannon::at(this as usize).unk_930() as i32) != 0 {
        let next = (crate::game::layouts::DaRotCannon::at(this as usize).unk_930() as i32) - 1;
        crate::game::layouts::DaRotCannon::at(this as usize).set_unk_930(next as u32);
    }
    if (crate::game::layouts::DaRotCannon::at(this as usize).unk_930() as i32) == 3 {
        rot_cannon_reset_timer_scale(this);
    }
    if (crate::game::layouts::DaRotCannon::at(this as usize).unk_930() as i32) == 0 {
        if rot_cannon_pedestal_in_camera_window(this) != 0 {
            // observed: 0x8072E520 is not translated in this pass.
            abi_call1!(crate::platform::rel(0x8072_E520), this);
        }
        vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0A18));
    }
}

/// Rotates the pedestal step upward until it saturates at `0x2600`.
///
/// # Original
/// - Ghidra: `FUN_8072ec80` at `0x8072ec80` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072ec80_FUN_8072ec80.c`
///
/// # Arguments
/// * `this` - pedestal; countdown `+0x930`, step `+0x942`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the countdown reaches `0`, adds `0x200` to `+0x942`; if the result
/// exceeds `0x25FF` it clamps to `0x2600` and transitions to `0x80830A58`.
/// Finally recomputes the mirrored angles with [`rot_cannon_recompute_aim_angles`].
///
/// # Safety
/// `this` and its interface object must be live.
///
/// # Confidence
/// high - the clamp, descriptor and call are literal.
pub unsafe fn da_rot_cannon_execute_state_rotation_move(this: usize) {
    if (crate::game::layouts::DaRotCannon::at(this as usize).unk_930() as i32) != 0 {
        let next = (crate::game::layouts::DaRotCannon::at(this as usize).unk_930() as i32) - 1;
        crate::game::layouts::DaRotCannon::at(this as usize).set_unk_930(next as u32);
    }
    if (crate::game::layouts::DaRotCannon::at(this as usize).unk_930() as i32) == 0 {
        let step = (crate::game::layouts::DaRotCannon::at(this as usize).unk_942() as i16).wrapping_add(0x200);
        crate::game::layouts::DaRotCannon::at(this as usize).set_unk_942(step as u16);
        if 0x25FF < step as u16 {
            crate::game::layouts::DaRotCannon::at(this as usize).set_unk_942(0x2600);
            vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0A58));
        }
        rot_cannon_recompute_aim_angles(this);
    }
}

/// Rotates the pedestal step downward until it saturates at `0x2000`.
///
/// # Original
/// - Ghidra: `FUN_8072ed30` at `0x8072ed30` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072ed30_FUN_8072ed30.c`
///
/// # Arguments
/// * `this` - pedestal; step `+0x942`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Subtracts `0x200` from `+0x942`; when the result drops below `0x2001` it
/// clamps to `0x2000` and transitions to `0x808309D8`, then recomputes the
/// mirrored angles with [`rot_cannon_recompute_aim_angles`].
///
/// # Safety
/// `this` and its interface object must be live.
///
/// # Confidence
/// high - the clamp, descriptor and call are literal.
pub unsafe fn da_rot_cannon_execute_state_return_rotation_move(this: usize) {
    let step = (crate::game::layouts::DaRotCannon::at(this as usize).unk_942() as i16).wrapping_sub(0x200);
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_942(step as u16);
    if (step as u16) < 0x2001 {
        crate::game::layouts::DaRotCannon::at(this as usize).set_unk_942(0x2000);
        vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_09D8));
    }
    rot_cannon_recompute_aim_angles(this);
}


/// Constructs a `daHouseLight_c` actor (`0x958` bytes).
///
/// Installs class vtable `0x8080CBF0` at `+0x60`, an interface vtable
/// `0x8080CCD0` at `+0x3D0` with a self pointer at `+0x3D4`, initialises the
/// motion holder at `+0x3D8`, clears `+0x3F4`, initialises `+0x3F8`, and
/// builds two arrays: `0xE4`-byte elements (5) at `+0x438` and `0xC`-byte
/// elements (4) at `+0x8E0`.
///
/// # Original
/// `FUN_8072DC00`, `0x8072DC00`, 180 bytes,
/// `work/ghidra/rel-d_basesNP/export/8072dc00_FUN_8072dc00.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or 0 when allocation fails.
///
/// # Side effects
/// Allocates memory, calls the base constructor `0x80066FC0` (Ghidra drops its
/// `this` argument), and builds two arrays.
///
/// # Safety
/// The allocator and every element constructor must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class name is `// inferred:` from the
/// adjacent `daHouseLight_c` state table.
pub unsafe fn da_rot_cannon_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x958) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DaRotCannon::OFFSET_VPTR, crate::platform::rel(0x8080_CBF0));
        DaRotCannon::at(actor as usize).set_unk_3d0(crate::platform::rel(0x8080_CCD0));
        DaRotCannon::at(actor as usize).set_unk_3d4(actor as u32);
        abi_call1!(0x8006_9020, actor + DaRotCannon::OFFSET_UNK_3D8);
        DaRotCannon::at(actor as usize).set_unk_3f4(0);
        // unknown: 0x80169CD0 initialises an embedded motion sub-object.
        abi_call1!(0x8016_9CD0, actor + DaRotCannon::OFFSET_UNK_3F8);
        // unknown: 0x8007F7A0/0x8007F810 are the element constructor and
        // destructor passed to the array builder 0x802DC9A0.
        abi_call5!(
            0x802D_C9A0,
            actor + DaRotCannon::OFFSET_UNK_438,
            0x8007_F7A0,
            0x8007_F810,
            0xE4,
            5
        );
        // unknown: 0x80601E60/0x80601CD0 are the element constructor and
        // destructor passed to the array builder 0x802DC9A0.
        abi_call5!(
            0x802D_C9A0,
            actor + DaRotCannon::OFFSET_UNK_8E0,
            crate::platform::rel(0x8060_1E60u32),
            crate::platform::rel(0x8060_1CD0u32),
            0xC,
            4
        );
    }
    actor
}

/// Loads `g3d/houdai_rot.brres` and parents the model to the actor.
///
/// # Original
/// `FUN_8072E460`, `0x8072E460`, 184 bytes,
/// `work/ghidra/rel-d_basesNP/export/8072e460_FUN_8072e460.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - rotating-pedestal object from [`da_ship_cannon_c_class_init`]; accessor
///   `+0x3D8`, resource `+0x3F4`, model `+0x3F8`, parent `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads the BRRES, binds `houdai_rot` at priority `0x20`, parents the model,
/// then closes the accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the BRRES/pane names and the parent call are explicit.
pub unsafe fn rot_cannon_load_model(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaRotCannon::OFFSET_UNK_3D8,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_CBD4u32),
        crate::platform::rel(0x8080_CBBCu32)
    );
    DaRotCannon::at(actor).set_unk_3f4(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaRotCannon::OFFSET_UNK_3F4, crate::platform::rel(0x8080_CBD4u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaRotCannon::OFFSET_UNK_3F8,
        model_binding.as_mut_ptr() as u32,
        actor + DaRotCannon::OFFSET_UNK_3D8,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaRotCannon::OFFSET_UNK_3F8);
    abi_call2!(0x8016_A000, actor + DaRotCannon::OFFSET_UNK_3F8, actor + DaRotCannon::OFFSET_UNK_3D0);
    abi_call1!(0x8006_90E0, actor + DaRotCannon::OFFSET_UNK_3D8);
}

// ---------------------------------------------------------------------------
// Wave 54: `0x8072E7B0..0x8072ED30` rotating-pedestal state helpers
// ---------------------------------------------------------------------------

/// Resets the rotating-pedestal timer and scale fields.
///
/// # Original
/// - Ghidra: `FUN_8072e7b0` at `0x8072e7b0` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072e7b0_FUN_8072e7b0.c`
///
/// # Arguments
/// * `this` - pedestal object; countdown `+0x930`, flags `+0x944..+0x956`,
///   scale words `+0x910..+0x924`, `+0x948`, `+0x94C`, `+0x950`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `+0x944 = 1`, clears `+0x955`/`+0x956`, and writes the constant
/// `0x807CD5B0` to the six scale words and zero to `+0x948`/`+0x94C`/`+0x950`.
///
/// # Safety
/// `this` must be live for `+0x910..+0x958`.
///
/// # Confidence
/// high - every offset and constant is literal.
pub unsafe fn rot_cannon_reset_timer_scale(this: usize) {
    let value = platform::read_u32(crate::platform::rel(0x807C_D5B0));
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_944(1);
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_956(0);
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_948(0);
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_955(0);
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_910(f32::from_bits(value));
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_914(f32::from_bits(value));
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_94c(0);
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_950(0);
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_918(value);
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_91c(value);
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_920(value);
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_924(value);
}

/// Tests whether the pedestal position lies inside the camera/screen window.
///
/// # Original
/// - Ghidra: `FUN_8072eaa0` at `0x8072eaa0` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072eaa0_FUN_8072eaa0.c`
///
/// # Arguments
/// * `this` - pedestal; position `+0xAC`/`+0xB0`, margin `0x807CD634`.
///
/// # Returns
/// `1` when the position is inside the horizontal and vertical bounds, else `0`.
///
/// # Side effects
/// None; reads the view object through the global `0x80429E00`.
///
/// # Safety
/// The global at `0x80429E00` must point to the live view object.
///
/// # Confidence
/// medium - the four clamps are literal, but the view object's field roles are
/// `// inferred:` from their symmetric use.
pub unsafe fn rot_cannon_pedestal_in_camera_window(this: usize) -> u32 {
    let view = platform::read_u32(0x8042_9E00) as usize;
    let margin = platform::read_f32(crate::platform::rel(0x807C_D634));
    let inside = DBg::at(view as usize).unk_38() <= margin + crate::game::layouts::DBaseActor::at(this as usize).pos().x()
        && crate::game::layouts::DBaseActor::at(this as usize).pos().x() - margin
            <= DBg::at(view as usize).unk_38() + DBg::at(view as usize).unk_40()
        && crate::game::layouts::DBaseActor::at(this as usize).pos().y() <= DBg::at(view as usize).unk_3c()
        && DBg::at(view as usize).unk_3c() - DBg::at(view as usize).unk_44()
            <= crate::game::layouts::DBaseActor::at(this as usize).pos().y();
    inside as u32
}

/// Recomputes the five mirrored aim angles from the current rotation.
///
/// # Original
/// - Ghidra: `FUN_8072eb20` at `0x8072eb20` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072eb20_FUN_8072eb20.c`
///
/// # Arguments
/// * `this` - pedestal; direction byte `+0x348`, base yaw `+0x936`, step
///   `+0x942`, output yaws `+0x934`, `+0x93A..+0x940`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds or subtracts the step from the base yaw depending on `+0x348`, then
/// stores that yaw and its four `0x4000`-offset mirrors, sign-flipped.
///
/// # Safety
/// `this` must be live for `+0x934..+0x944`.
///
/// # Confidence
/// high - the signed halfword arithmetic and all five stores are literal.
pub unsafe fn rot_cannon_recompute_aim_angles(this: usize) {
    let base = crate::game::layouts::DaRotCannon::at(this as usize).unk_936() as i16;
    let step = crate::game::layouts::DaRotCannon::at(this as usize).unk_942() as i16;
    let value = if crate::game::layouts::DActor::at(this as usize).facing() == 0 {
        base.wrapping_add(step)
    } else {
        base.wrapping_sub(step)
    };

    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_934(value as u16);
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_93a(value.wrapping_neg() as u16);
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_93c((value.wrapping_add(0x4000)).wrapping_neg() as u16);
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_93e((value.wrapping_add(i16::MIN)).wrapping_neg() as u16);
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_940((value.wrapping_sub(0x4000)).wrapping_neg() as u16);
}

// ---------------------------------------------------------------------------
// Wave 98, cluster 2: rotating-pedestal helper tail
// (0x8072DD00..0x8072F0D0)
// ---------------------------------------------------------------------------
//
// The pedestal whose step state was translated in wave 54
// ([`rot_cannon_reset_timer_scale`], [`rot_cannon_pedestal_in_camera_window`], [`rot_cannon_recompute_aim_angles`], [`da_rot_cannon_execute_state_rotation_wait`],
// [`da_rot_cannon_execute_state_rotation_move`], [`da_rot_cannon_execute_state_return_rotation_move`]). Fields used here: `+0x348` rotation
// direction byte, `+0x394` interface object, `+0x3F8` model, `+0x400` arm
// count, `+0x404` range block, `+0x438` first of five `0xE4`-byte effect
// records, `+0x8AC..+0x8D0` ten speed words, `+0x8D4..+0x90C` five cached bone
// positions, `+0x910..+0x924` the four-slot value ring, `+0x92C` variant flag,
// `+0x934` yaw, `+0x944..+0x956` the arm-tween state.

/// Starts the pedestal's five-effect overshoot state.
///
/// # Original
/// - Ghidra: `FUN_8072DD00` at `0x8072dd00` (456 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072dd00_FUN_8072dd00.c`
/// - Removed: the modelled `_savegpr_26` prologue call (`0x802DCD70`) and the
///   `_restgpr_26` epilogue call (`0x802DCDBC`). The prologue `bl` returns no
///   value; `lwz r8,4(r3)` and `lfs f1,0xB0(r3)` right after it consume the
///   incoming actor, and the epilogue `bl` was passed `1`, which is simply the
///   routine's `r3` return (`li r3,1` before it).
///
/// # Arguments
/// - `actor`: the pedestal actor, incoming `r3`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Derives the variant bits from `+0x04`, seeds yaw `+0x934`, the variant flag
/// `+0x92C`, direction `+0x348`, the ten speed words `+0x8AC..+0x8D0`, the
/// tilt `+0x104` and the height `+0xB0`; rebuilds the `+0x3D8` block through
/// [`rot_cannon_load_model`]; creates the first effect record at `+0x438` plus four more
/// at `0xE4` stride (writing the mirrored yaws `+0x93A..+0x940`); then fires
/// interface descriptor `0x808309D8`.
///
/// # Safety
/// `actor` must be live with writable effect records.
///
/// # Confidence
/// medium - every table index, store and call is literal; `0x8007FB10` has no
/// recovered prototype.
pub unsafe fn rot_cannon_start_overshoot(actor: usize) -> u32 {
    let flags = FBase::at(actor).params();
    let one = platform::read_f32(crate::platform::rel(0x807C_D5B0));

    // 0x807CD590 holds the eight yaw steps 0x0000, 0x2000..0xE000.
    crate::game::layouts::DaRotCannon::at(actor as usize).set_unk_934(crate::game::layouts::RecRotCannonStartOvershootBlock::at(crate::platform::rel(0x807C_D590)).unk_0((flags & 7) as usize));
    crate::game::layouts::DaRotCannon::at(actor as usize).set_unk_92c((flags >> 4) & 1);
    crate::game::layouts::DActor::at(actor as usize).set_facing(((flags >> 8) & 1) as u8);

    for slot in 0..10 {
        crate::game::layouts::RecRotCannonStartOvershootActor::at(actor as usize).set_unk_8ac(slot, one);
    }

    // 0x807CD5A0 = { 0x8000, 0x0000 } and 0x807CD5A8 = { 8.0f, -24.0f }.
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((crate::game::layouts::RecRotCannonStartOvershootBlock::at(crate::platform::rel(0x807C_D5A0)).unk_0_x1(((flags >> 3) & 2) as usize)) as i16);
    let tilt = crate::game::layouts::RecRotCannonStartOvershootBlock::at(crate::platform::rel(0x807C_D5A8)).unk_0_x1_f32_arr(((flags >> 2) & 4) as usize);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + tilt);

    crate::platform::in_frame(crate::platform::rel(0x8072_E460u32), || rot_cannon_load_model(actor));

    // Ten-word parameter block: the 1.0 triple followed by the offset vector
    // (-17, 24, 17, 4) that also serves as `0x8007FB10`'s third argument.
    let mut block = crate::platform::GuestLocal::new( [0u32; 10]);
    block[0] = 1.0f32.to_bits();
    block[1] = 1.0f32.to_bits();
    block[2] = 1.0f32.to_bits();
    block[3] = (-17.0f32).to_bits();
    block[4] = 24.0f32.to_bits();
    block[5] = 17.0f32.to_bits();
    block[6] = 4.0f32.to_bits();

    abi_call6!(
        0x8007_FB10,
        actor + DaRotCannon::OFFSET_UNK_438,
        actor,
        block.as_mut_ptr().add(3) as u32,
        1,
        crate::game::layouts::DActor::at(actor as usize).layer() as u32,
        block.as_mut_ptr() as u32
    );
    abi_call1!(0x8007_F900, actor + DaRotCannon::OFFSET_UNK_438);

    // The four remaining records use the -10/20/10/4 offset vector.
    block[3] = (-10.0f32).to_bits();
    block[4] = 20.0f32.to_bits();
    block[5] = 10.0f32.to_bits();
    block[6] = 4.0f32.to_bits();

    let mut record = actor + DaRotCannon::OFFSET_UNK_51C;
    let mut yaw_slot = actor + DaRotCannon::OFFSET_UNK_93A;
    let mut step: i16 = 0;
    let mut index = 1;
    while index < 5 {
        abi_call6!(
            0x8007_FB10,
            record,
            actor,
            block.as_mut_ptr().add(3) as u32,
            1,
            crate::game::layouts::DActor::at(actor as usize).layer() as u32,
            block.as_ptr() as u32
        );
        let yaw = (crate::game::layouts::DaRotCannon::at(actor as usize).unk_934() as i16)
            .wrapping_add(step)
            .wrapping_neg();
        platform::write_u16(yaw_slot, yaw as u16);
        abi_call2!(0x8007_FD80, record, yaw_slot);
        abi_call1!(0x8007_F900, record);

        index += 1;
        record += 0xE4;
        yaw_slot += 2;
        step = step.wrapping_add(0x4000);
    }

    vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_09D8));
    1
}

/// Resets the pedestal's five effect records.
///
/// # Original
/// - Ghidra: `FUN_8072DF90` at `0x8072df90` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072df90_FUN_8072df90.c`
///
/// # Arguments
/// * `this` - the pedestal; first record at `+0x438`.
///
/// # Returns
/// The constant `1`.
///
/// # Side effects
/// Calls `0x8007F950` on the five `0xE4`-byte records.
///
/// # Safety
/// All five records must be constructed.
///
/// # Confidence
/// high - the loop bound and stride are literal.
pub unsafe fn rot_cannon_reset_effect_records(this: usize) -> u32 {
    let mut record = this + DaRotCannon::OFFSET_UNK_438;
    let mut index = 0;
    while index < 5 {
        abi_call1!(0x8007_F950, record);
        index += 1;
        record += 0xE4;
    }
    1
}

/// Rebuilds the pedestal model transform and caches five bone positions.
///
/// # Original
/// - Ghidra: `FUN_8072DFE0` at `0x8072dfe0` (580 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072dfe0_FUN_8072dfe0.c`
///
/// # Arguments
/// * `this` - the pedestal; position `+0xAC..+0xB4`, angles `+0x100..+0x104`,
///   matrix `+0x7C`, model `+0x3F8`, bone offsets `+0xDC`, five cached
///   positions `+0x8D4..+0x90C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Normalises the angle triple, builds `+0x7C`, writes the three rotations,
/// binds matrix and `+0xDC` into the model, then reads bone translations for
/// slots `1`, `5`, `4`, `2`, `3` into `+0x8D4`, `+0x8E0`, `+0x8EC`, `+0x8F8`
/// and `+0x904`, shifting the last four by `(0,+8,0)`, `(0,-8,0)`, `(-8,0,0)`
/// and `(8,0,0)` respectively.
///
/// # Safety
/// `this` must be live with the `+0x3F8` model constructed.
///
/// # Confidence
/// medium - the five calls, offsets and constants are literal; the bone slots
/// are `// inferred:` from the call arguments.
pub unsafe fn rot_cannon_rebuild_transform_cache_bones(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16),
    ]);
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (this + DBaseActor::OFFSET_MATRIX) as u32,
    );

    let mut pitch = crate::platform::GuestLocal::new( [angles[1]]);
    abi_call2!(0x8016_EDD0, this + DBaseActor::OFFSET_MATRIX, pitch.as_mut_ptr() as u32);
    let mut yaw = crate::platform::GuestLocal::new( [angles[0]]);
    abi_call2!(0x8016_ECB0, this + DBaseActor::OFFSET_MATRIX, yaw.as_mut_ptr() as u32);
    let mut roll = crate::platform::GuestLocal::new( [angles[2]]);
    abi_call2!(0x8016_EEF0, this + DBaseActor::OFFSET_MATRIX, roll.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, this + DaRotCannon::OFFSET_UNK_3F8, this + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, this + DaRotCannon::OFFSET_UNK_3F8, this + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, this + DaRotCannon::OFFSET_UNK_3F8, 0);

    // A 3x4 matrix keeps its translation at word offsets 3, 7 and 11.
    let mut bone = crate::platform::GuestLocal::new( [0u32; 12]);
    abi_call3!(0x8016_8180, this + DaRotCannon::OFFSET_UNK_3F8, 1, bone.as_mut_ptr() as u32);
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_8d4(f32::from_bits(bone[3]));
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_8d8(f32::from_bits(bone[7]));
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_8dc(bone[11]);

    abi_call3!(0x8016_8180, this + DaRotCannon::OFFSET_UNK_3F8, 5, bone.as_mut_ptr() as u32);
    let mut offset = crate::platform::GuestLocal::new( [0u32; 12]);
    call_f32x3_u32(0x801C_0BD0, 0.0, 8.0, 0.0, offset.as_mut_ptr() as u32);
    abi_call3!(
        0x801C_0540,
        bone.as_mut_ptr() as u32,
        offset.as_mut_ptr() as u32,
        bone.as_mut_ptr() as u32
    );
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_8e0(bone[3]);
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_8e4(bone[7]);
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_8e8(bone[11]);

    abi_call3!(0x8016_8180, this + DaRotCannon::OFFSET_UNK_3F8, 4, bone.as_mut_ptr() as u32);
    let mut offset = crate::platform::GuestLocal::new( [0u32; 12]);
    call_f32x3_u32(0x801C_0BD0, 0.0, -8.0, 0.0, offset.as_mut_ptr() as u32);
    abi_call3!(
        0x801C_0540,
        bone.as_mut_ptr() as u32,
        offset.as_mut_ptr() as u32,
        bone.as_mut_ptr() as u32
    );
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_8ec(bone[3]);
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_8f0(bone[7]);
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_8f4(bone[11]);

    abi_call3!(0x8016_8180, this + DaRotCannon::OFFSET_UNK_3F8, 2, bone.as_mut_ptr() as u32);
    let mut offset = crate::platform::GuestLocal::new( [0u32; 12]);
    call_f32x3_u32(0x801C_0BD0, -8.0, 0.0, 0.0, offset.as_mut_ptr() as u32);
    abi_call3!(
        0x801C_0540,
        bone.as_mut_ptr() as u32,
        offset.as_mut_ptr() as u32,
        bone.as_mut_ptr() as u32
    );
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_8f8(bone[3]);
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_8fc(bone[7]);
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_900(bone[11]);

    abi_call3!(0x8016_8180, this + DaRotCannon::OFFSET_UNK_3F8, 3, bone.as_mut_ptr() as u32);
    let mut offset = crate::platform::GuestLocal::new( [0u32; 12]);
    call_f32x3_u32(0x801C_0BD0, 8.0, 0.0, 0.0, offset.as_mut_ptr() as u32);
    abi_call3!(
        0x801C_0540,
        bone.as_mut_ptr() as u32,
        offset.as_mut_ptr() as u32,
        bone.as_mut_ptr() as u32
    );
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_904(bone[3]);
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_908(bone[7]);
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_90c(bone[11]);
}

/// Steps one arm value toward its limit.
///
/// # Original
/// - Ghidra: `FUN_8072E800` at `0x8072e800` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072e800_FUN_8072e800.c`
///
/// # Arguments
/// * `target` - upper limit `1.5` for the closing arm, lower limit for the
///   reopening arm.
/// * `step` - per-frame increment (`0.08` or `0.04` at the call sites).
/// * `this` - the pedestal; direction byte `+0x955`.
/// * `value` - address of the value being stepped (`+0x910` or `+0x914`).
///
/// # Returns
/// `1` when the limit was reached (the value is then clamped), else `0`.
///
/// # Side effects
/// Writes the stepped value back to `value`.
///
/// # Safety
/// `value` must be a writable `f32` slot.
///
/// # Confidence
/// medium - the C prints the arguments as `double`; both call sites load
/// single-precision constants, so the body is reconstructed with `f32`.
pub unsafe fn rot_cannon_step_arm_value(target: f32, step: f32, this: usize, value: usize) -> u32 {
    let mut reached = 0u32;
    let mut next;
    if crate::game::layouts::DaRotCannon::at(this as usize).unk_955() == 0 {
        next = platform::read_f32(value) + step;
        if target <= next {
            reached = 1;
            next = target;
        }
    } else {
        next = platform::read_f32(value) - step;
        let floor = platform::read_f32(crate::platform::rel(0x807C_D5B0));
        if next <= floor {
            reached = 1;
            next = floor;
        }
    }
    platform::write_f32(value, next);
    reached
}

/// Runs the pedestal's arm-tween state machine.
///
/// # Original
/// - Ghidra: `FUN_8072E860` at `0x8072e860` (572 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072e860_FUN_8072e860.c`
///
/// # Arguments
/// * `this` - the pedestal; state `+0x944`, end flags `+0x94C`/`+0x950`,
///   direction `+0x955`, repeat counter `+0x948`, ring index `+0x956`, edge
///   bits `+0x954`, value ring `+0x910..+0x924`, speed words `+0x8AC..+0x8D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// In state `1` steps `+0x914` by `1.5 ± 0.08` and `+0x910` by `0.75 ± 0.04`,
/// flipping `+0x955` and moving to state `2` when both finish. In state `2` it
/// resets the pair to `1.15`/`1.075` and, after five flips, returns to state
/// `0` with the ten speed words set to `1.0`. Every active frame appends to
/// the four-slot ring at `+0x918` and mirrors the two newest values into the
/// edge pairs `+0x8B4..+0x8D0` selected by `+0x954`.
///
/// # Safety
/// `this` must be live for the whole `+0x8AC..+0x956` block.
///
/// # Confidence
/// high - every constant, ring index and edge mask is literal.
pub unsafe fn rot_cannon_run_arm_tween(this: usize) {
    let state = crate::game::layouts::DaRotCannon::at(this as usize).unk_944() as i32;
    if state != 0 {
        if state == 1 {
            let mut finished = 0;
            if crate::game::layouts::DaRotCannon::at(this as usize).unk_950() == 0 {
                if rot_cannon_step_arm_value(
                    platform::read_f32(crate::platform::rel(0x807C_D61C)),
                    platform::read_f32(crate::platform::rel(0x807C_D620)),
                    this,
                    this + DaRotCannon::OFFSET_UNK_914,
                ) != 0
                {
                    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_950(1);
                    finished = 1;
                }
            } else {
                finished = 1;
            }
            if crate::game::layouts::DaRotCannon::at(this as usize).unk_94c() == 0 {
                if rot_cannon_step_arm_value(
                    platform::read_f32(crate::platform::rel(0x807C_D624)),
                    platform::read_f32(crate::platform::rel(0x807C_D628)),
                    this,
                    this + DaRotCannon::OFFSET_UNK_910,
                ) != 0
                {
                    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_94c(1);
                    finished += 1;
                }
            } else {
                finished += 1;
            }
            if finished == 2 {
                crate::game::layouts::DaRotCannon::at(this as usize).set_unk_94c(0);
                let direction = crate::game::layouts::DaRotCannon::at(this as usize).unk_955() ^ 1;
                crate::game::layouts::DaRotCannon::at(this as usize).set_unk_950(0);
                crate::game::layouts::DaRotCannon::at(this as usize).set_unk_955(direction);
                if direction == 0 {
                    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_944(2);
                }
            }
        } else if state == 2 {
            if crate::game::layouts::DaRotCannon::at(this as usize).unk_955() == 0 {
                crate::game::layouts::DaRotCannon::at(this as usize).set_unk_914(platform::read_f32(crate::platform::rel(0x807C_D62C)));
                crate::game::layouts::DaRotCannon::at(this as usize).set_unk_910(platform::read_f32(crate::platform::rel(0x807C_D630)));
                crate::game::layouts::DaRotCannon::at(this as usize).set_unk_955(1);
            } else {
                let counter = (crate::game::layouts::DaRotCannon::at(this as usize).unk_948() as i32) + 1;
                crate::game::layouts::DaRotCannon::at(this as usize).set_unk_914(platform::read_f32(crate::platform::rel(0x807C_D5B0)));
                crate::game::layouts::DaRotCannon::at(this as usize).set_unk_910(platform::read_f32(crate::platform::rel(0x807C_D5B0)));
                crate::game::layouts::DaRotCannon::at(this as usize).set_unk_955(crate::game::layouts::DaRotCannon::at(this as usize).unk_955() ^ 1);
                crate::game::layouts::DaRotCannon::at(this as usize).set_unk_948((counter) as u32);
                if 4 < counter {
                    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_944(0);
                    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_954(0);
                    let one = platform::read_f32(crate::platform::rel(0x807C_D5B0));
                    for slot in 0..10 {
                        crate::game::layouts::RecRotCannonRunArmTweenThis::at(this as usize).set_unk_8ac(slot, one);
                    }
                    return;
                }
            }
        }

        let first = crate::game::layouts::DaRotCannon::at(this as usize).unk_910();
        crate::game::layouts::DaRotCannon::at(this as usize).set_unk_8ac(first);
        let index = crate::game::layouts::DaRotCannon::at(this as usize).unk_956() as usize;
        crate::game::layouts::RecRotCannonRunArmTweenThis::at(this as usize).set_unk_918(index,
            crate::game::layouts::DaRotCannon::at(this as usize).unk_914().to_bits(),
        );
        let previous = (crate::game::layouts::DaRotCannon::at(this as usize).unk_956().wrapping_sub(2) & 3) as usize;
        let second = crate::game::layouts::RecRotCannonRunArmTweenThis::at(this as usize).unk_918(previous);
        crate::game::layouts::DaRotCannon::at(this as usize).set_unk_8b0(second);
        crate::game::layouts::DaRotCannon::at(this as usize).set_unk_956(crate::game::layouts::DaRotCannon::at(this as usize).unk_956().wrapping_add(1) & 3);

        let edges = crate::game::layouts::DaRotCannon::at(this as usize).unk_954();
        if edges & 8 != 0 {
            crate::game::layouts::DaRotCannon::at(this as usize).set_unk_8b4(crate::game::layouts::DaRotCannon::at(this as usize).unk_8ac().to_bits());
            crate::game::layouts::DaRotCannon::at(this as usize).set_unk_8b8(second);
        }
        if edges & 4 != 0 {
            crate::game::layouts::DaRotCannon::at(this as usize).set_unk_8bc(crate::game::layouts::DaRotCannon::at(this as usize).unk_8ac().to_bits());
            crate::game::layouts::DaRotCannon::at(this as usize).set_unk_8c0(crate::game::layouts::DaRotCannon::at(this as usize).unk_8b0());
        }
        if edges & 2 != 0 {
            crate::game::layouts::DaRotCannon::at(this as usize).set_unk_8c4(crate::game::layouts::DaRotCannon::at(this as usize).unk_8ac().to_bits());
            crate::game::layouts::DaRotCannon::at(this as usize).set_unk_8c8(crate::game::layouts::DaRotCannon::at(this as usize).unk_8b0());
        }
        if edges & 1 != 0 {
            crate::game::layouts::DaRotCannon::at(this as usize).set_unk_8cc(crate::game::layouts::DaRotCannon::at(this as usize).unk_8ac().to_bits());
            crate::game::layouts::DaRotCannon::at(this as usize).set_unk_8d0(crate::game::layouts::DaRotCannon::at(this as usize).unk_8b0());
        }
    }
}

/// Destroys a registered pedestal object.
///
/// # Original
/// - Ghidra: `FUN_8072F0D0` at `0x8072f0d0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072f0d0_FUN_8072f0d0.c`
///
/// # Arguments
/// * `object` - object to release, or `0`.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `object` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(object, 0)` and, when `free > 0`, `0x802B9280(object)`.
///
/// # Safety
/// `object` must be null or a live registered object.
///
/// # Confidence
/// high - the standard registered-destructor shape, all literals explicit.
pub unsafe fn rot_cannon_destroy_pedestal(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Emits the four-arm burst effect and the four trailing particle records.
///
/// Picks a quarter-turn base from `+0x934`, walks four arms `0x4000` apart,
/// places each arm `16.0` from the `+0x8D4`/`0x8D8` centre and emits the
/// `0x15B` effect with an id taken from the shipped `3`/`5` cells. A second loop
/// spawns `"Wm_en_burst_ss"` for the slots selected by the `0x807CD608` mask
/// byte and stores that byte at `+0x954`.
///
/// # Original
/// - Ghidra: `FUN_8072e520` at `0x8072E520` (644 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072e520_FUN_8072e520.c`
///
/// # Arguments
/// * `this` - object with `+0x934` angle, `+0x92C` mode, `+0x8D4`/`+0x8D8` arm
///   offsets, `+0x8E0` particle records (stride `0xC`) and `+0x954` output mask.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80064610`, `0x8006A4B0`, `0x80198C30` and `0x8016C890`; writes
/// `+0x954`.
///
/// # Safety
/// `this` must be a live emitter; `0x80429D60` must hold the `main.dol` effect
/// manager.
///
/// # Confidence
/// medium - both `qr3` loads are u16 (GQR3 = 0x00050005); the effect ids and the
/// mask table are read from the image, but their engine meaning is inferred.
pub unsafe fn rot_cannon_emit_arm_burst(this: usize) {
    // observed: the save helper 0x802DCD5C preserves r3; r25 = this.
    let inverse256 = platform::read_f32(crate::platform::rel(0x807C_D610));
    let sixteen = platform::read_f32(crate::platform::rel(0x807C_D614));
    let zero = platform::read_f32(crate::platform::rel(0x807C_D5D0));

    let angle = crate::game::layouts::DaRotCannon::at(this as usize).unk_934() as i16;
    let mut arm_angle: u16 = 0;
    let mut quarter = false;
    if angle == 0x2000 || angle == 0x6000 || angle == -0x6000 || angle == -0x2000 {
        arm_angle = 0x2000;
        quarter = true;
    }

    let mut position = crate::platform::GuestLocal::at_frame(0x24, [0f32; 3]);
    for index in 0..4usize {
        let radians = arm_angle as f32 * inverse256;
        let cosine = f32_of_f32(0x8023_7C40, radians);
        position[0] = crate::game::layouts::DaRotCannon::at(this as usize).unk_8d4() + sixteen * cosine;
        let sine = f32_of_f32(0x8023_7BD0, radians);
        position[1] = crate::game::layouts::DaRotCannon::at(this as usize).unk_8d8() + sixteen * sine;
        position[2] = zero;

        // observed: the emit gate depends on the quarter flag and on `+0x92C`;
        // `3056` = 0xBF0. The branches below are the stream's, not the prose's.
        let mode = crate::game::layouts::DaRotCannon::at(this as usize).unk_92c() as i32;
        let skip = if quarter {
            if mode == 0 {
                (2..4).contains(&index)
            } else {
                index < 2
            }
        } else if mode == 0 {
            index == 3
        } else {
            index == 1
        };

        if !skip {
            // observed 0x8072E680/0x8072E68C: `lwz 0(r30)` / `lwz 0(r29)` with
            // `r30`/`r29` advanced by 4 each pass - the id table is indexed.
            let id = if quarter {
                crate::game::layouts::RecRotCannonEmitArmBurstBlock::at(crate::platform::rel(0x807C_D5F8)).unk_0(index)
            } else {
                crate::game::layouts::RecRotCannonEmitArmBurstBlock::at(crate::platform::rel(0x807C_D5E8)).unk_0(index)
            };
            let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
            abi_call5!(
                0x8006_4610,
                0x15B,
                (id << 4) | 0x200 | (FBase::at(this).params() & 0x30_0000),
                position.as_mut_ptr() as usize,
                0,
                0
            );
            abi_call2!(
                0x8006_A4B0,
                record.as_mut_ptr() as usize,
                position.as_mut_ptr() as usize
            );
            abi_call4!(
                0x8019_8C30,
                platform::read_u32(0x8042_9D60),
                0x2A4,
                record.as_mut_ptr() as usize,
                0
            );
        }

        arm_angle = arm_angle.wrapping_add(0x4000);
    }

    // observed: the mask byte index is `(u16)+0x934 >> 13`.
    let index = (crate::game::layouts::DaRotCannon::at(this as usize).unk_934() >> 13) as usize;
    let mask = crate::game::layouts::RecRotCannonEmitArmBurstBlock::at(crate::platform::rel(0x807C_D608)).unk_0_u8(index);
    let lifetime = platform::read_f32(crate::platform::rel(0x807C_D618));
    let mut bit = 8u8;
    for slot in 0..4usize {
        if mask & bit != 0 {
            let record = this + DaRotCannon::OFFSET_UNK_8E0 + slot * 0xC;
            let mut spawn = crate::platform::GuestLocal::new( [
                SRotCannonSlotS::at(record).unk_0(),
                SRotCannonSlotS::at(record as usize).word_b(),
                lifetime.to_bits(),
            ]);
            abi_call5!(
                0x8016_C890,
                crate::platform::rel(0x8080_CBE0u32),
                0,
                spawn.as_mut_ptr() as usize,
                0,
                0
            );
        }
        bit >>= 1;
    }
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_954(mask);
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8072f1f0` at `0x8072F1F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072f1f0_FUN_8072f1f0.c`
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
/// - Ghidra: `FUN_8072f1f0` at `0x8072F1F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072f1f0_FUN_8072f1f0.c`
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
pub unsafe fn call_interface_slot_18_8072f1f0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8072f220` at `0x8072F220` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072f220_FUN_8072f220.c`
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
/// - Ghidra: `FUN_8072f220` at `0x8072F220` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072f220_FUN_8072f220.c`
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
pub unsafe fn call_interface_slot_24_8072f220(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
