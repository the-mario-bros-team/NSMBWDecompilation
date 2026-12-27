//! `daEnBlockStaffRoll_c`: 12 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80a22110Patch, ActUnk80a22110SrtElement};
use crate::game::layouts::{ActUnk80a223f0};
use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActorMultiState, DBaseActor};
use crate::game::layouts::{DaEnBlockStaffRoll};
use crate::game::layouts::{DBgParameter, DaEnBlockStaffRollNode, DaEnBlockStaffRollPlayer};
use crate::game::layouts::{DaEnBlockStaffRollPatch};


/// Class-Z allocating constructor: `0x808` bytes, four animation holders and
/// the class vtable.
///
/// # Original
/// - Ghidra: `FUN_80a22110` at `0x80A22110` (232 bytes)
/// - Symbol: `daEnBlockStaffRoll_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a22110_FUN_80a22110.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocation failed.
///
/// # Side effects
/// Allocates `0x808` zeroed bytes; initialises `+0x534` and `+0x698`, the two
/// holders at `+0x6BC`/`+0x6FC`, the holder at `+0x740` (temporary
/// `0x803295D8`, final `0x80329578`) and the holder at `+0x76C` (temporary
/// `0x803295D8`, final `0x80329548`); clears `+0x6B4`, `+0x6B8`, `+0x73C`,
/// `+0x744`, `+0x748`, `+0x768`, `+0x770`, `+0x774` and `+0x794`.
///
/// # Safety
/// Must run on a PowerPC target (or ABI-compatible host) with the REL loaded.
///
/// # Confidence
/// high - the size, all four holder initialisations, the three vtable stores
/// and every cleared word are literal.
pub unsafe fn class_init_80a22110() -> usize {
    let actor = call1(FN_801628C0, 0x808) as usize;
    if actor != 0 {
        call1(FN_80094E80, actor as u32);
        platform::write_u32(actor + DBase::OFFSET_VPTR, EN58_VT_BASE);
        call1(FN_8007F7A0, (actor + 0x534) as u32);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(EN58_VT_CLASS_Z));
        call1(FN_80069020, (actor + 0x698) as u32);
        DaEnBlockStaffRoll::at(actor).set_model_handle(0);
        DaEnBlockStaffRoll::at(actor).set_broken_model_handle(0);
        call1(FN_80169CD0, (actor + DaEnBlockStaffRoll::OFFSET_MODEL_HOLDER_A) as u32);
        call1(FN_80169CD0, (actor + DaEnBlockStaffRoll::OFFSET_MODEL_HOLDER_B) as u32);
        DaEnBlockStaffRoll::at(actor).set_unk_73c(0);
        DaEnBlockStaffRoll::at(actor).set_unk_740(EN58_VT_ANIM_TEMP);
        DaEnBlockStaffRoll::at(actor).set_unk_744(0);
        DaEnBlockStaffRoll::at(actor).set_unk_748(0);
        call1(FN_8016A5E0, (actor + 0x74C) as u32);
        DaEnBlockStaffRoll::at(actor).set_unk_740(EN58_VT_ANIM_Z);
        DaEnBlockStaffRoll::at(actor).set_unk_768(0);
        DaEnBlockStaffRoll::at(actor).set_unk_76c(EN58_VT_ANIM_TEMP);
        DaEnBlockStaffRoll::at(actor).set_unk_770(0);
        DaEnBlockStaffRoll::at(actor).set_unk_774(0);
        call1(FN_8016A5E0, (actor + 0x778) as u32);
        DaEnBlockStaffRoll::at(actor).set_unk_76c(EN58_VT_ANIM_SECOND);
        DaEnBlockStaffRoll::at(actor).set_unk_794(0);
    }
    actor
}

/// Class-Z main per-frame handler: sets loop mode `0xB` on the latched side holders,
/// advances the owner and the animation, integrates the ride height and runs the three
/// sub-steps.
///
/// # Original
/// - Ghidra: `FUN_80a223f0` at `0x80A223F0` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a223f0_FUN_80a223f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; latches at `+0x7E4`/`+0x7E8`, owner at `+0x394`,
///   animation at `+0x76C`, height accumulator at `+0x7D0`, base height at
///   `+0x61C`, holder at `+0x534`.
///
/// # Returns
/// `1` unconditionally.
///
/// # Side effects
/// Applies loop mode `0xB` to the active side holders, advances the owner
/// (vtable `+0x10`) and the `+0x76C` holder (vtable `+0x14`), adds the player
/// object's `+0x3F8` to `+0x7D0`, writes the y position (`OFFSET_POS + 4`) as accumulator plus
/// `+0x61C`, advances `+0x534`, and calls [`rebuild_staff_roll_matrix_80a225a0`], `0x800217B0` and
/// `0x80A22B20`.
///
/// # Safety
/// `this` must be a live class-Z actor; the owner and holders must be valid.
///
/// # Confidence
/// medium - every call and offset is literal; the `+0x7D0` accumulator is
/// described as a height because it is added to the position's `y` at `+0xB0`,
/// and `0x80A22B20` is not translated (its export ends in `halt_baddata`).
pub unsafe fn update_staff_roll_frame_80a223f0(this: usize) -> u32 {
    if DaEnBlockStaffRoll::at(this).holder_a_latch() != 0 {
        call3(
            EN58_FN_8016A0F0,
            (this + DaEnBlockStaffRoll::OFFSET_MODEL_HOLDER_A) as u32,
            0xB,
            1,
        );
    }
    if DaEnBlockStaffRoll::at(this).holder_b_latch() != 0 {
        call3(
            EN58_FN_8016A0F0,
            (this + DaEnBlockStaffRoll::OFFSET_MODEL_HOLDER_B) as u32,
            0xB,
            1,
        );
    }

    // Both objects are embedded: `addi r3,r31,0x394` / `0x76C`, vtable at
    // their first word.
    let owner = this + DActorMultiState::OFFSET_STATE_MGR;
    let owner_step = platform::read_u32(platform::read_u32(owner) as usize + 0x10) as usize;
    call1(owner_step, owner as u32);

    let animation = this + 0x76C;
    let animation_step = platform::read_u32(platform::read_u32(animation) as usize + 0x14) as usize;
    call1(animation_step, animation as u32);

    let player = call1(FN_80162590, this as u32) as usize;
    let height = DaEnBlockStaffRoll::at(this).height_accumulator()
        + DaEnBlockStaffRollPlayer::at(player).unk_3f8();
    DaEnBlockStaffRoll::at(this).set_height_accumulator(height);
    ActUnk80a223f0::at(this).set_unk_b0(height + DaEnBlockStaffRoll::at(this).base_height());

    call1(FN_8007FDA0, (this + 0x534) as u32);
    crate::platform::call1(crate::platform::rel(0x80A2_25A0usize), this as u32);
    call1(EN58_FN_800217B0, this as u32);
    call1(crate::platform::rel(EN58_FN_80A22B20), this as u32);
    1
}

/// Chooses which of the two class-Z animation holders is active.
///
/// # Original
/// - Ghidra: `FUN_80a224c0` at `0x80A224C0` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a224c0_FUN_80a224c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; owner at `+0x394`, holders at `+0x6BC`/`+0x6FC`,
///   latches at `+0x7E4`/`+0x7E8`.
///
/// # Returns
/// `1` unconditionally.
///
/// # Side effects
/// Tests the owner state against `0x80B6F968`; on a match it advances the
/// `+0x6FC` holder and sets `+0x7E8`, otherwise it advances `+0x6BC` and sets
/// `+0x7E4`.
///
/// # Safety
/// The owner chain and both holders must be valid.
///
/// # Confidence
/// medium - the two branches, both latches and both virtual calls are literal;
/// the state word at `0x80B6F968` is a BSS descriptor, so its `StateID` name
/// is not recoverable.
pub unsafe fn select_staff_roll_holder_80a224c0(this: usize) -> u32 {
    let owner = this + DActorMultiState::OFFSET_STATE_MGR;
    let getter = platform::read_u32(platform::read_u32(owner) as usize + 0x28) as usize;
    let state = call1(getter, owner as u32) as usize;
    let test = platform::read_u32(platform::read_u32(state) as usize + 0x14) as usize;
    if call2(test, state as u32, crate::platform::rel(EN58_STATE_Z2)) != 0 {
        let update = platform::read_u32(DaEnBlockStaffRoll::at(this).model_holder_b() as usize + 0x14) as usize;
        call1(update, (this + DaEnBlockStaffRoll::OFFSET_MODEL_HOLDER_B) as u32);
        DaEnBlockStaffRoll::at(this).set_holder_b_latch(1);
    } else {
        let update = platform::read_u32(DaEnBlockStaffRoll::at(this).model_holder_a() as usize + 0x14) as usize;
        call1(update, (this + DaEnBlockStaffRoll::OFFSET_MODEL_HOLDER_A) as u32);
        DaEnBlockStaffRoll::at(this).set_holder_a_latch(1);
    }
    1
}

/// Rebuilds the class-Z transform, commits it to the active holder and patches
/// the per-node material colour of the active one.
///
/// # Original
/// - Ghidra: `FUN_80a225a0` at `0x80A225A0` (360 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a225a0_FUN_80a225a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; position at `+0xAC`, angles at `+0x100..+0x104`,
///   scratch matrix at `+0x7C`, scale at `+0xDC`, owner at `+0x394`, holders
///   at `+0x6BC`/`+0x6FC`, mode at `+0x7EC`.
///
/// # Side effects
/// Rotates the position, builds and commits the matrix, then tests the owner
/// state against `0x80B6F968`. On a match it commits to the `+0x6FC` holder;
/// otherwise it commits to `+0x6BC` and calls [`patch_staff_roll_colours_80a22710`] with the colour
/// word selected from the table at `0x80B2B7C0` by `+0x7EC`.
///
/// # Safety
/// The owner chain, both holders and the `+0x7C` matrix must be valid.
///
/// # Confidence
/// medium - the call sequence, the table base and the mode word are literal;
/// the `+0x7EC` index is bounded only by the table's four entries, which the
/// export does not check.
pub unsafe fn rebuild_staff_roll_matrix_80a225a0(this: usize) {
    // observed: position `r1 + 0x20`, angles `r1 + 0x18`, the three components
    // `r1 + 0x10`/`0xC`/`8`, the colour word `r1 + 0x14`.
    let mut position = crate::platform::GuestLocal::at_frame(0x20, [
        DBaseActor::at(this).pos().x(),
        DBaseActor::at(this).pos().y(),
        DBaseActor::at(this).pos().z(),
    ]);
    let mut rotation = crate::platform::GuestLocal::at_frame(0x18, [
        DBaseActor::at(this).angle().x() as u16,
        DBaseActor::at(this).angle().y() as u16,
        DBaseActor::at(this).angle().z() as u16,
    ]);
    call3(
        FN_80064AF0,
        position.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        1,
    );
    call4_f64x3(
        FN_801C0BD0,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        (this + DBaseActor::OFFSET_MATRIX) as u32,
    );

    let mut component_a = crate::platform::GuestLocal::at_frame(0x10, [rotation[1]]);
    call2(
        FN_8016EDD0,
        (this + DBaseActor::OFFSET_MATRIX) as u32,
        component_a.as_mut_ptr() as u32,
    );
    let mut component_b = crate::platform::GuestLocal::at_frame(0xC, [rotation[0]]);
    call2(
        FN_8016ECB0,
        (this + DBaseActor::OFFSET_MATRIX) as u32,
        component_b.as_mut_ptr() as u32,
    );
    let mut component_c = crate::platform::GuestLocal::at_frame(8, [rotation[2]]);
    call2(
        FN_8016EEF0,
        (this + DBaseActor::OFFSET_MATRIX) as u32,
        component_c.as_mut_ptr() as u32,
    );

    let owner = this + DActorMultiState::OFFSET_STATE_MGR;
    let getter = platform::read_u32(platform::read_u32(owner) as usize + 0x28) as usize;
    let state = call1(getter, owner as u32) as usize;
    let test = platform::read_u32(platform::read_u32(state) as usize + 0x14) as usize;
    if call2(test, state as u32, crate::platform::rel(EN58_STATE_Z2)) != 0 {
        call2(FN_8016A170, (this + DaEnBlockStaffRoll::OFFSET_MODEL_HOLDER_B) as u32, (this + DBaseActor::OFFSET_MATRIX) as u32);
        call2(FN_8016A150, (this + DaEnBlockStaffRoll::OFFSET_MODEL_HOLDER_B) as u32, (this + DBaseActor::OFFSET_SCALE) as u32);
        call2(FN_8016A1A0, (this + DaEnBlockStaffRoll::OFFSET_MODEL_HOLDER_B) as u32, 0);
    } else {
        call2(FN_8016A170, (this + DaEnBlockStaffRoll::OFFSET_MODEL_HOLDER_A) as u32, (this + DBaseActor::OFFSET_MATRIX) as u32);
        call2(FN_8016A150, (this + DaEnBlockStaffRoll::OFFSET_MODEL_HOLDER_A) as u32, (this + DBaseActor::OFFSET_SCALE) as u32);
        call2(FN_8016A1A0, (this + DaEnBlockStaffRoll::OFFSET_MODEL_HOLDER_A) as u32, 0);
        let index = DaEnBlockStaffRoll::at(this).colour_index() as usize;
        let mut colour = crate::platform::GuestLocal::at_frame(0x14, [crate::game::layouts::En58Dat80b2b7c0Record::at(crate::platform::rel(EN58_DAT_80B2B7C0)).entry(index)]);
        let colour_addr = colour.as_mut_ptr() as usize;
        platform::in_frame(crate::platform::rel(0x80A2_2710u32), || patch_staff_roll_colours_80a22710(this, 1, colour_addr));
    }
}

/// Patches the packed colour of every node of the `+0x6BC` model from a
/// four-byte override block.
///
/// # Original
/// - Ghidra: `FUN_80a22710` at `0x80A22710` (260 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a22710_FUN_80a22710.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; model holder at `+0x6BC`.
/// * `mode` - value handed to both the colour reader and the colour writer.
/// * `patch` - four bytes; a non-zero byte replaces one channel, the fourth
///   byte is always written.
///
/// # Side effects
/// For every node of the holder: resolves the node payload, reads its packed
/// colour, applies the four conditional bytes and writes the result back
/// through `0x801685E0`.
///
/// # Safety
/// The holder must be initialised and `patch` readable for four bytes; the
/// node payload chain must be valid.
///
/// # Confidence
/// medium - the loop, the node resolution, the four conditional bytes and both
/// helpers are literal. The export renders the third byte as a `CONCAT21`
/// shift; it is written here as a masked insert, the only reading consistent
/// with the first two bytes (see the coverage doc).
pub unsafe fn patch_staff_roll_colours_80a22710(this: usize, mode: u32, patch: usize) {
    // observed: holder `r1 + 0x14`, node `r1 + 0x10`, colour `r1 + 0xC`, the
    // copy handed on `r1 + 8`.
    let mut holder = crate::platform::GuestLocal::at_frame(0x14, [call1(FN_80168400, (this + DaEnBlockStaffRoll::OFFSET_MODEL_HOLDER_A) as u32)]);
    let mut index = 0u32;
    // observed: the export re-reads the node count on every iteration.
    while index < call1(EN58_FN_8023B8C0, holder.as_mut_ptr() as u32) {
        let node = call2(EN58_FN_80168480, (this + DaEnBlockStaffRoll::OFFSET_MODEL_HOLDER_A) as u32, index) as usize;
        let payload = if DaEnBlockStaffRollNode::at(node).unk_3c() == 0 {
            0
        } else {
            node + DaEnBlockStaffRollNode::at(node).unk_3c() as usize
        } + 0x20;

        let mut node_ref = crate::platform::GuestLocal::at_frame(0x10, [payload as u32]);
        // observed: 0x8023D300 leaves the colour unwritten when the node's entry
        // is empty, so the original goes on with what its slot already held.
        let mut colour = crate::platform::GuestLocal::at_frame_unwritten(0xC, [0u32]);
        call3(
            EN58_FN_8023D300,
            node_ref.as_mut_ptr() as u32,
            mode,
            colour.as_mut_ptr() as u32,
        );

        let mut value = colour[0];
        let bytes = [
            ActUnk80a22110Patch::at(patch).unk_0(),
            DaEnBlockStaffRollPatch::at(patch).unk_1(),
            DaEnBlockStaffRollPatch::at(patch).unk_2(),
            DaEnBlockStaffRollPatch::at(patch).unk_3(),
        ];
        if bytes[0] != 0 {
            value = (value & 0x00FF_FFFF) | ((bytes[0] as u32) << 24);
        }
        if bytes[1] != 0 {
            value = (value & 0xFF00_FFFF) | ((bytes[1] as u32) << 16);
        }
        if bytes[2] != 0 {
            value = (value & 0xFFFF_00FF) | ((bytes[2] as u32) << 8);
        }
        value = (value & 0xFFFF_FF00) | bytes[3] as u32;
        // observed: the bytes are patched in the slot itself (`stb` to `r1 + 0xC..`).
        colour[0] = value;

        let mut out = crate::platform::GuestLocal::at_frame(8, [value]);
        call5(
            FN_801685E0,
            (this + DaEnBlockStaffRoll::OFFSET_MODEL_HOLDER_A) as u32,
            index,
            mode,
            out.as_mut_ptr() as u32,
            0,
        );
        index += 1;
    }
}

/// Frees a class-Z block without running a destructor.
///
/// # Original
/// - Ghidra: `FUN_80a22ae0` at `0x80A22AE0` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a22ae0_FUN_80a22ae0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Block to free; may be null.
/// * `free_flag` - positive values free the block.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280` for a non-null block with a positive flag. Unlike
/// [`destroy_state_id_80a21f90`] there is no destructor call.
///
/// # Safety
/// `this` must be a live instance or null.
///
/// # Confidence
/// high - the two guards and the single call are literal; the export prints
/// the call without arguments, so `this` is passed explicitly (`// inferred:`
/// from the twin at `0x80A21F90`).
pub unsafe fn free_staff_roll_block_80a22ae0(this: usize, free_flag: i32) -> usize {
    if this != 0 && free_flag > 0 {
        call1(FN_802B9280, this as u32);
    }
    this
}

/// Collision/timer gate used by the class-Z frame step.
///
/// # Original
/// - Ghidra: `FUN_80a22b50` at `0x80A22B50` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a22b50_FUN_80a22b50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; mode at `+0x7F8`, query block at `+0x7C0`, word at
///   `+0x804`.
///
/// # Returns
/// `1` while the mode is not `10` or when the query result is `2` or `3` (the mode
/// is then reset to `1`); `0` while the result is outside `2..=3`.
///
/// # Side effects
/// One four-argument collision query through `0x800E76A0` and a mode write.
///
/// # Safety
/// The query context must be initialised.
///
/// # Confidence
/// high - the mode check, the query arguments and the `(result - 2) < 2`
/// window are literal.
pub unsafe fn check_staff_roll_gate_80a22b50(this: usize) -> u32 {
    if DaEnBlockStaffRoll::at(this).gate_state() == 10 {
        let result = call4(
            EN58_FN_800E76A0,
            platform::read_u32(EN58_DAT_8042A0D0),
            (this + 0x7C0) as u32,
            DaEnBlockStaffRoll::at(this).unk_804(),
            1,
        );
        if result.wrapping_sub(2) < 2 {
            DaEnBlockStaffRoll::at(this).set_gate_state(1);
            return 1;
        }
        return 0;
    }
    1
}

/// Deleting destructor of block A's state class.
///
/// The usual two-stage form: the engine state destructor `0x8015F800` runs
/// for any non-null record, and the free callback `0x802B9280` only when the
/// caller asks for it with a positive `free_flag`.
///
/// # Original
/// - Ghidra: `FUN_80a23180` at `0x80A23180` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a23180_FUN_80a23180.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: state record to tear down; may be null.
/// - `free_flag`: positive values release the block.
///
/// # Returns
/// `state`, unchanged, so the caller can chain the release.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)`; for a positive flag, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be a live record of this class or null.
///
/// # Confidence
/// high - the null test, the base call and the `> 0` free test are literal,
/// and the shape is identical to the wave-58 deleting destructors.
pub unsafe fn delete_staff_roll_state_80a23180(state: usize, free_flag: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if free_flag > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// First `0x802DCBFC` this-adjusting forwarder of block A.
///
/// # Original
/// - Ghidra: `FUN_80a232a0` at `0x80A232A0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a232a0_FUN_80a232a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// Same modelled `r12` convention as [`s_f_state_id_da_en_keronpa_execute_state`].
///
/// # Confidence
/// medium - the three-argument call is literal; the `r12` receiver shuffle is
/// outside the printed body.
pub unsafe fn call_interface_slot_18_80a232a0(param_1: u32, param_2: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second `0x802DCBFC` this-adjusting forwarder of block A.
///
/// # Original
/// - Ghidra: `FUN_80a232d0` at `0x80A232D0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a232d0_FUN_80a232d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// Same modelled `r12` convention as [`s_f_state_id_da_en_keronpa_execute_state`].
///
/// # Confidence
/// medium - identical to [`call_interface_slot_18_80a232a0`]; the call itself is literal.
pub unsafe fn call_interface_slot_24_80a232d0(param_1: u32, param_2: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Height gate: retires the actor once `+0xB0` clears the `8.0`-raised
/// threshold.
///
/// # Original
/// - Ghidra: `FUN_80a22b20` at `0x80A22B20` (44 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a22b20_FUN_80a22b20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xB0` is its height.
///
/// # Side effects
/// Returns immediately unless `*(f32*)(this + 0xB0)` is at least
/// `8.0 + *(f32*)(*(u32*)0x80429E00 + 0x3C)`; otherwise tail-branches to
/// `0x80162510(this)`.
///
/// # Safety
/// The actor, the SDA pointer and the shutdown helper must be valid.
///
/// # Confidence
/// medium - the `fcmpo` + `cror 2,1,1` + `bnelr` sequence is the exact
/// "return unless greater-or-equal" form (unordered also returns), and the tail branch
/// resolves to `0x80162510`; that callee reads only `r3`, so the live `f1`
/// threshold is not part of its signature.
pub unsafe fn retire_staff_roll_at_height_80a22b20(this: usize) {
    let owner = platform::read_u32(W138_PTR_80429E00) as usize;
    let threshold = read_f32(crate::platform::rel(W138_DAT_80B2B7BC)) + DBgParameter::at(owner).y();
    let height = DBaseActor::at(this).pos().y();

    // observed 0x80A22B40: `cror 2,1,2` (word 4c411382) sets CR0.EQ = GT|EQ and
    // `0x80A22B44 bclr 4,2` returns on LT and unordered, so the tail runs for
    // `height >= threshold`.
    if !(height >= threshold) {
        return;
    }
    call1(W138_FN_80162510, this as u32);
}

// --- 138c.1 `0x80A22820` `staffRollBlock` model/animation binder -------------

/// Binds the two `staffRollBlock` model families (intact and broken block) and
/// their clip sequences for this actor.
///
/// The binder is straight-line code: one holder reset, two `0x800DF180` model
/// allocations, and the usual `0x80239E30`/`0x80169D90`/`0x80167420`/
/// `0x80167800`/`0x80166830`/`0x80166BD0` chain that installs a model, its
/// animation element, its SRT element and its pattern element. The variant
/// index is `q = (s32)(+0x7FC) / 16` (a signed divide), written by the initialiser at
/// `0x80A22258` from the constructor word; each of the three 14-pointer arrays
/// at `0x80B398B8`/`0x80B398F0`/`0x80B39928` supplies one name per variant.
///
/// The `0x80167B20` frame argument comes from the compiler's `(f32)(s32)`
/// conversion of a word built from the low nibble and sign bit of `+0x7FC`
/// (`rlwinm 28,0,3` / `rlwinm 1,31,31` / `subf` / `rlwinm 4,0,31` / `add` /
/// `xoris 0x8000` / `lfd` / `fsubs`), i.e. the signed remainder
/// `(s32)word % 16`.
///
/// # Original
/// - Ghidra: `FUN_80a22820` at `0x80A22820` (700 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a22820_FUN_80a22820.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `staffRollBlock` actor; `+0x698` the model holder root,
///   `+0x6B4`/`+0x6B8` the two model handles, `+0x6BC`/`+0x6FC` their animation
///   elements, `+0x740`/`+0x76C` the SRT and pattern elements, and `+0x7FC` the
///   variant word.
///
/// # Side effects
/// Resets and re-binds the holder at `+0x698`, allocates two models through
/// `0x800DF180`, writes every handle above, and calls `0x8000F1B0`/
/// `0x8000F0F0` on two stack words to build the animation suffixes. The
/// virtual call `(+0x6BC)->+0x18(+0x6BC, +0x76C)` attaches the pattern element
/// to the SRT element.
///
/// # Safety
/// `this` must be a live actor of at least `0x800` bytes; the archive behind
/// `0x8042A038` and the `0x80377C48` record must be loaded.
///
/// # Confidence
/// medium - all 175 instructions decode and every callee/offset is literal; the
/// role of the two `0x8000F1B0`/`0x8000F0F0` suffix stacks and of the nibble
/// frame word are inferred from their use, and the export renders them as
/// `GQR0` noise.
pub unsafe fn bind_staff_roll_models_80a22820(this: usize) {
    // observed: `addi r3,r3,0x698` / `li r4,-1` / `lwz r5,0x7C48(r4=0x80370000)`
    // / `li r6,0` / `li r7,0x20` / `bl 0x800690C0`.
    let holder_param = platform::read_u32(W156_PTR_80377C48);
    let _ = call5(FN_800690C0, (this + 0x698) as u32, 0xFFFF_FFFF, holder_param, 0, 0x20);

    // observed: `lwz r3,-0xA038(r31=0x80430000)` / `addi r3,r3,4` /
    // `addi r4,r30,0x17C` / `addi r5,r30,0x160` / `bl 0x800DF180`.
    let archive = platform::read_u32(W156_PTR_8042A038).wrapping_add(4);
    let model = call3(FN_800DF180, archive, crate::platform::rel(W156_STR_80B3997C) as u32, crate::platform::rel(W156_STR_80B39960) as u32);
    DaEnBlockStaffRoll::at(this).set_model_handle(model);

    // observed: `lwz r6,0x7FC(r28)` then the truncating `srawi 4` + `addze`
    // pair, i.e. a signed divide by 16.
    let variant_word = DaEnBlockStaffRoll::at(this).variant_word();
    let index = (variant_word as i32) / 16;
    // observed: `rlwinm r3,r6,28,0,3` / `rlwinm r5,r6,1,31,31` / `subf` /
    // `rlwinm r3,r3,4,0,31` / `add r0,r3,r5` / `xoris r0,r0,0x8000` /
    // `lfd f0,0x40` / `fsubs f31,f0,f1` with `f1 = 2^52 + 2^31`.
    // That sequence is the signed remainder `word % 16`: `rlwinm 28,0,3` puts
    // the low nibble at the top, `rlwinm 1,31,31` is the sign bit, and the
    // rotate back by 4 then `add` corrects negatives.
    let frame = ((variant_word as i32) % 16) as f32;

    // observed: `addi r3,r30,0xB8` / `lwzx r4,r3,r29` (r29 = index*4) /
    // `bl 0x80239E30` with r3 = this+0x6B4.
    let block_name = platform::read_u32((crate::platform::rel(W156_TABLE_80B398B8) as i32).wrapping_add(index * 4) as u32 as usize);
    let named = call2(FN_80239E30, (this + DaEnBlockStaffRoll::OFFSET_MODEL_HANDLE) as u32, block_name);

    // observed: `li r0,0x69` / `li r4,0x5F` / three `stb` -> `"_ii\0"`, copied
    // to 0x38(r1); then `stw r26(model),0x3C(r1)` and
    // `bl 0x8000F1B0(0x3C,3,0x38)`. The helper appends a suffix to the name
    // word on the stack.
    let mut suffix_ii = crate::platform::GuestLocal::at_frame(0x38, [0x5Fu8, 0x69, 0x69, 0x00]);
    let mut name_ii = crate::platform::GuestLocal::at_frame(0x3C, named);
    let _ = call3(
        W156_FN_8000F1B0,
        ((name_ii.as_mut_ptr() as *mut u32)) as u32,
        3,
        suffix_ii.as_mut_ptr() as u32,
    );
    // observed: `li r4,0x1E` / `li r3,0x2D` / `li r0,0x28` -> `"\x1E-(\0"`,
    // copied to 0x2C(r1); `stw r26(model),0x30(r1)`; `bl 0x8000F0F0(0x30,2,0x2C)`.
    let mut suffix_dash = crate::platform::GuestLocal::at_frame(0x2C, [0x1Eu8, 0x2D, 0x28, 0x00]);
    let mut name_dash = crate::platform::GuestLocal::at_frame(0x30, named);
    let _ = call3(
        W156_FN_8000F0F0,
        ((name_dash.as_mut_ptr() as *mut u32)) as u32,
        2,
        suffix_dash.as_mut_ptr() as u32,
    );

    // observed: `stw r26,0x1C(r1)` / `bl 0x80169D90(this+0x6BC,&0x1C,this+0x698,0x327,1,0)`.
    let mut chain_param = crate::platform::GuestLocal::at_frame(0x1C, named);
    let _ = call6(
        FN_80169D90,
        (this + DaEnBlockStaffRoll::OFFSET_MODEL_HOLDER_A) as u32,
        ((chain_param.as_mut_ptr() as *mut u32)) as u32,
        (this + 0x698) as u32,
        0x327,
        1,
        0,
    );
    let _ = call1(FN_80064BF0, (this + DaEnBlockStaffRoll::OFFSET_MODEL_HOLDER_A) as u32);

    // observed: `addi r4,r30,0xF0` / `lwzx r4,r4,r29` / `bl 0x8023A270`
    // with r3 = this+0x6B4.
    let srt_name = platform::read_u32((crate::platform::rel(W156_TABLE_80B398F0) as i32).wrapping_add(index * 4) as u32 as usize);
    let srt = call2(FN_8023A270, (this + DaEnBlockStaffRoll::OFFSET_MODEL_HANDLE) as u32, srt_name);
    let mut srt_in = crate::platform::GuestLocal::at_frame(0x18, named);
    let mut srt_name_word = crate::platform::GuestLocal::at_frame(0x14, srt);
    let _ = call6(
        FN_80167420,
        (this + 0x740) as u32,
        ((srt_in.as_mut_ptr() as *mut u32)) as u32,
        ((srt_name_word.as_mut_ptr() as *mut u32)) as u32,
        (this + 0x698) as u32,
        0,
        1,
    );
    let mut srt_attach = crate::platform::GuestLocal::at_frame(0x24, srt);
    let _ = call5(
        FN_80167800,
        (this + 0x740) as u32,
        (this + DaEnBlockStaffRoll::OFFSET_MODEL_HOLDER_A) as u32,
        ((srt_attach.as_mut_ptr() as *mut u32)) as u32,
        0,
        1,
    );
    // observed: `lfs f1,-0x4834(r4=0x80B30000)` = 0.0f, r3 = this+0x6BC,
    // r4 = this+0x740.
    let _ = w156_call_fuu(FN_80169F80, read_f32(crate::platform::rel(W156_F32_80B2B7CC)), (this + DaEnBlockStaffRoll::OFFSET_MODEL_HOLDER_A) as u32, (this + 0x740) as u32);
    // observed: `fmr f1,f31` / `addi r3,r28,0x740` / `li r4,0` / `bl 0x80167B20`.
    let _ = w156_call_fuu(FN_80167B20, frame, (this + 0x740) as u32, 0);

    // observed: `addi r4,r30,0x128` / `lwzx r4,r4,r29` / `bl 0x8023A200`.
    let pat_name = platform::read_u32((crate::platform::rel(W156_TABLE_80B39928) as i32).wrapping_add(index * 4) as u32 as usize);
    let pat = call2(FN_8023A200, (this + DaEnBlockStaffRoll::OFFSET_MODEL_HANDLE) as u32, pat_name);
    let mut pat_in = crate::platform::GuestLocal::at_frame(0x10, named);
    let mut pat_name_word = crate::platform::GuestLocal::at_frame(0xC, pat);
    let _ = call6(
        FN_80166830,
        (this + 0x76C) as u32,
        ((pat_in.as_mut_ptr() as *mut u32)) as u32,
        ((pat_name_word.as_mut_ptr() as *mut u32)) as u32,
        (this + 0x698) as u32,
        0,
        1,
    );
    let mut pat_attach = crate::platform::GuestLocal::at_frame(0x20, pat);
    let _ = call5(
        FN_80166BD0,
        (this + 0x76C) as u32,
        (this + DaEnBlockStaffRoll::OFFSET_MODEL_HOLDER_A) as u32,
        ((pat_attach.as_mut_ptr() as *mut u32)) as u32,
        0,
        0,
    );

    // observed: `lwz r12,0x6BC(r28)` / `lwz r12,0x18(r12)` / `mtspr CTR` /
    // `bctrl` with r3 = this+0x6BC, r4 = this+0x76C.
    let srt_element = DaEnBlockStaffRoll::at(this).model_holder_a() as usize;
    let attach = ActUnk80a22110SrtElement::at(srt_element).unk_18() as usize;
    let _ = call2(attach, (this + DaEnBlockStaffRoll::OFFSET_MODEL_HOLDER_A) as u32, (this + 0x76C) as u32);
    // observed: `lfs f1,-0x4850(r4)` = 1.0f, r3 = this+0x76C, r4 = 0.
    let _ = w156_call_fuu(FN_80166F10, read_f32(crate::platform::rel(W156_F32_80B2B7B0)), (this + 0x76C) as u32, 0);

    // observed: `addi r4,r30,0x1A4` / `addi r5,r30,0x18C` / `bl 0x800DF180`
    // with r3 = *(0x8042A038)+4.
    // observed: `lwz r3,-0x5FC8(r31)` again: the archive pointer is re-read.
    let archive = platform::read_u32(W156_PTR_8042A038).wrapping_add(4);
    let broken = call3(FN_800DF180, archive, crate::platform::rel(W156_STR_80B399A4) as u32, crate::platform::rel(W156_STR_80B3998C) as u32);
    DaEnBlockStaffRoll::at(this).set_broken_model_handle(broken);
    let broken_name = call2(FN_80239E30, (this + DaEnBlockStaffRoll::OFFSET_BROKEN_MODEL_HANDLE) as u32, crate::platform::rel(W156_STR_80B399A4) as u32);
    let mut broken_param = crate::platform::GuestLocal::at_frame(8, broken_name);
    let _ = call6(
        FN_80169D90,
        (this + DaEnBlockStaffRoll::OFFSET_MODEL_HOLDER_B) as u32,
        ((broken_param.as_mut_ptr() as *mut u32)) as u32,
        (this + 0x698) as u32,
        0x20,
        1,
        0,
    );
    let _ = call1(FN_80064BF0, (this + DaEnBlockStaffRoll::OFFSET_MODEL_HOLDER_B) as u32);
    let _ = call1(FN_800690E0, (this + 0x698) as u32);
}

/// State `Wait`, entry: does nothing.
///
/// # Original
/// - Address: `0x80A22EA0` (`d_enemiesNP`), 4 bytes.
/// - Listing: `tools/disasm-ppc.js`.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_en_block_staff_roll_initialize_state_wait(_this: usize) {
}

/// State `Wait`, every frame: handles a hit while the word `+0x800` is zero.
///
/// # Original
/// - Address: `0x80A22EC0` (`d_enemiesNP`), 16 bytes.
/// - Listing: `tools/disasm-ppc.js`.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_en_block_staff_roll_execute_state_wait(this: usize) {
    if crate::platform::read_u32(this + 0x800) == 0 {
        bump_staff_roll_block_80a22bd0(this);
    }
}

/// State `Wait`, leave: does nothing.
///
/// # Original
/// - Address: `0x80A22EB0` (`d_enemiesNP`), 4 bytes.
/// - Listing: `tools/disasm-ppc.js`.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_en_block_staff_roll_finalize_state_wait(_this: usize) {
}

/// Handles a hit on the staff roll block. With the mode word `+0x7F8` zero it
/// sends a request to the manager at `0x80429E18`, calls `0x800D0470` and
/// `0x8007F950` and removes the block; otherwise it bumps the block and builds
/// the item request for `0x80022600`.
///
/// # Original
/// - Address: `0x80A22BD0` (`d_enemiesNP`), 476 bytes.
/// - Listing: `tools/disasm-ppc.js`.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// medium - calls, constants and offsets are literal; the request layouts are inferred from the stores. Not proven by a run.
pub unsafe fn bump_staff_roll_block_80a22bd0(this: usize) {
    let manager = this + 0x394;
    let get_state = crate::platform::read_u32(crate::platform::read_u32(manager) as usize + 0x28);
    let current = crate::platform::call1(get_state as usize, manager as u32);
    let is_same = crate::platform::read_u32(crate::platform::read_u32(current as usize) as usize + 0x14);
    if crate::platform::call2(is_same as usize, current, crate::platform::rel(0x80B6_F928)) == 0 {
        return;
    }
    let mut mode = crate::platform::call1(0x8002_12C0, this as u32);
    let owner = crate::platform::call1(0x8016_2590, this as u32) as usize;
    if crate::platform::read_u32(owner + 0x410) != 0 {
        mode = 0;
    }
    let mode = mode & 0xFF;
    if mode == 0 {
        return;
    }

    if crate::platform::read_u32(this + 0x7F8) == 0 {
        let offset = crate::platform::read_f32(crate::platform::rel(0x80B2_B7BC));
        // Two floats, four bytes and a zero halfword.
        let mut request = crate::platform::GuestLocal::new([0u32; 4]);
        request[0] = (crate::platform::read_f32(this + 0xAC) - offset).to_bits();
        request[1] = (offset + crate::platform::read_f32(this + 0xB0)).to_bits();
        request[2] = u32::from_be_bytes([crate::platform::read_u8(this + 0x68D), 1, 1, crate::platform::read_u8(this + 0x694)]);
        crate::platform::call2(0x8008_7F40, crate::platform::read_u32(0x8042_9E18), request.as_mut_ptr() as u32);
        let owner = crate::platform::read_u32(0x8042_A1C8) as usize;
        crate::platform::call5(
            0x800D_0470,
            crate::platform::read_u32(0x8042_9FC8),
            (this + 0x7C0) as u32,
            u32::from(crate::platform::read_u8(owner + 0x120E)),
            3,
            crate::platform::read_u32(this + 0x7F4),
        );
        crate::platform::call1(0x8007_F950, (this + 0x534) as u32);
        crate::platform::call1(0x8016_2510, this as u32);
        return;
    }

    if mode == 1 {
        crate::platform::call2(
            crate::platform::read_u32(crate::platform::read_u32(this + 0x60) as usize + crate::game::vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            this as u32,
            0x8035_2AF4,
        );
        crate::platform::write_u8(this + 0x68A, 2);
        crate::platform::write_u8(this + 0x689, 0);
    } else {
        crate::platform::call2(
            crate::platform::read_u32(crate::platform::read_u32(this + 0x60) as usize + crate::game::vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            this as u32,
            0x8035_2B34,
        );
        crate::platform::write_u8(this + 0x68A, 1);
        crate::platform::write_u8(this + 0x689, 1);
    }
    check_staff_roll_gate_80a22b50(this);
    let mut item = crate::platform::GuestLocal::new([0u32; 6]);
    item[0] = crate::platform::read_u32(this + 0xAC);
    item[1] = crate::platform::read_u32(this + 0xB0);
    item[2] = crate::platform::read_u32(this + 0xB4);
    item[3] = u32::from(crate::platform::read_u8(this + 0x694)) << 24;
    item[4] = crate::platform::read_u32(this + 0x7F8);
    crate::platform::call2(0x8002_2600, this as u32, item.as_mut_ptr() as u32);
}
