//! `daEnRotBlock_c`: 13 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80af5d70Target};
use crate::game::enemies::*;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DaEnRotBlock};
use crate::game::layouts::{DaEnRotBlockEntry};
use crate::game::layouts::{FBase};


/// `test_lift` actor constructor body.
///
/// Runs the base constructor, installs class vtable `0x80B63988`, resets the
/// model holder at `+0x524` and the animation holder at `+0x544`, primes the
/// motion helper at `+0x55C` and clears the tracked target word at `+0x640`.
/// The matching allocator is not in this address block.
///
/// # Original
/// - Ghidra: `FUN_80af57a0` at `0x80AF57A0` (104 bytes)
/// - Symbol: `daEnRotBlock_c::daEnRotBlock_c()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af57a0_FUN_80af57a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - freshly allocated `test_lift` object.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs the base constructor and three sub-object initialisers, and writes
/// `+0x60`, `+0x524`, `+0x540`, `+0x544`, `+0x55C` and `+0x640`.
///
/// # Safety
/// `this` must be a writable object of at least the class size.
///
/// # Confidence
/// high - every initialiser and store is literal; only the callee names are
/// unknown.
pub unsafe fn da_en_rot_block_c(this: usize) -> usize {
    call1(FN_80094E80, this as u32);
    platform::write_u32(this + crate::game::layouts::DActor::OFFSET_VPTR, crate::platform::rel(0x80B6_3988));
    call1(FN_80069020, (this + 0x524) as u32);
    DaEnRotBlock::at(this).set_resource(0);
    call1(FN_8016A2F0, (this + 0x544) as u32);
    call1(FN_8007F7A0, (this + 0x55C) as u32);
    DaEnRotBlock::at(this).set_target_id(0);
    this
}

/// Acquires the door/lift target and enters the `daEnRotBlock_c` `Move` state.
///
/// Finds a player through [`find_matching_actor_80af5e50`], snapshots its position through
/// [`record_rot_block_target_80af5ee0`], then calls the class vtable slot `+0xD4` with the
/// `daEnRotBlock_c::StateID_Move` descriptor at `0x80B77BB0`.
///
/// # Original
/// - Ghidra: `FUN_80af5be0` at `0x80AF5BE0` (92 bytes)
/// - Symbol: `daEnRotBlock_c::executeState_Search()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af5be0_FUN_80af5be0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `daEnRotBlock_c` actor.
///
/// # Side effects
/// Writes the snapshot fields through [`record_rot_block_target_80af5ee0`] and may switch state.
///
/// # Safety
/// `this` must be a live actor with a class vtable at `+0x60`.
///
/// # Confidence
/// medium - the descriptor identity is established by the state table; the
/// export prints [`find_matching_actor_80af5e50`] without an argument, so the receiver is
/// passed explicitly here.
pub unsafe fn execute_state_search_80af5be0(this: usize) {
    let target = crate::platform::in_frame(crate::platform::rel(0x80AF_5E50u32), || find_matching_actor_80af5e50(this));
    if target != 0 {
        crate::platform::in_frame(crate::platform::rel(0x80AF_5EE0u32), || record_rot_block_target_80af5ee0(this, target));
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(platform::read_u32(vtable + crate::game::vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize, this as u32, crate::platform::rel(0x80B7_7BB0));
    }
}

// --- 135b.7 `0x80AF5C60` `daEnRotBlock_c` guide-angle placement --------------

/// Places the `daEnRotBlock_c` lift on a pivot around its guide object.
///
/// The guide is resolved from `+0x640`. Its `+0x104` angle plus a quarter turn
/// is written into the actor's `+0x104`, widened as an unsigned halfword and
/// scaled by `1/256` into turns; `0x80237C40` and `0x80237BD0` then return the
/// cosine and sine of the same turns. The layout is the guide position plus a
/// radius `(+0x644`, `+0x648)` rotated by that angle, minus the offset triple
/// `(+0xD0, +0xD4, +0xD8)`; z only receives `- +0xD8`.
///
/// # Original
/// - Ghidra: `FUN_80af5c60` at `0x80AF5C60` (260 bytes)
/// - Symbol: `daEnRotBlock_c::executeState_Move()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af5c60_FUN_80af5c60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the lift; `+0x640` the guide id, `+0x644`/`+0x648` the two radius
///   components, `+0x100`/`+0x104` its angles.
///
/// # Side effects
/// Writes `+0x104`, `+0xAC`, `+0xB0` and `+0xB4`.
///
/// # Safety
/// The guide id must resolve and the actor must be live.
///
/// # Confidence
/// high - both trig calls, the two `qr3` widens and the four-term placement are
/// literal; the second `psq_l` re-loads the identical stack halfword, so both
/// functions consume the same turns.
pub unsafe fn execute_state_move_80af5c60(this: usize) {
    let guide = call1(FN_80162D00, DaEnRotBlock::at(this).target_id()) as usize;
    let guide_x = DBaseActor::at(guide).pos().x();
    let guide_y = DBaseActor::at(guide).pos().y();

    let angle = (DBaseActor::at(guide).angle().z()).wrapping_add(0x4000);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((angle as u16) as i16);

    // observed: `sth r30,10(r1)` + `psq_l f1,0(r1+10),3,1` and the second
    // `sth r30,8(r1)` + `psq_l f1,0(r1+8),3,1`; both are `(f32)(u16)angle`.
    let turns = (angle as u16) as f32 * read_f32(crate::platform::rel(W153_F32_80B31460));
    let cosine = w141_cos16(turns);
    let sine = w141_sin16(turns);

    let radius_x = DaEnRotBlock::at(this).radius_x();
    let radius_z = DaEnRotBlock::at(this).radius_z();

    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(crate::game::layouts::DBaseActor::at(this as usize).pos().z() - crate::game::layouts::DBaseActor::at(this as usize).center_offset().z());
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x((guide_x + (radius_x * cosine - radius_z * sine)) -crate::game::layouts::DBaseActor::at(this as usize).center_offset().x());
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y((guide_y + (radius_x * sine + radius_z * cosine)) -crate::game::layouts::DBaseActor::at(this as usize).center_offset().y());
}


/// Registers the two `daEnRotBlock_c` states: `Search` and `Move`.
/// Both use vtable `0x80B63C90` and callback `0x80AF6190`.
///
/// # Original
/// - Ghidra: `FUN_80af5fd0` at `0x80AF5FD0` (448 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af5fd0_FUN_80af5fd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates two `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data and readable parameter blocks/name strings.
///
/// # Confidence
/// high - two distinct `daEnRotBlock_c::StateID_*` strings.
pub unsafe fn register_rot_block_states() {
    register_state(
        crate::platform::rel(0x80B7_7B60),
        crate::platform::rel(0x80B7_7B70),
        crate::platform::rel(0x80B6_3C50), // StateID_Search
        crate::platform::rel(0x80B6_3C90),
        crate::platform::rel(0x80B6_3C08),
        crate::platform::rel(0x80AF_6190),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_7BA0),
        crate::platform::rel(0x80B7_7BB0),
        crate::platform::rel(0x80B6_3C70), // StateID_Move
        crate::platform::rel(0x80B6_3C90),
        crate::platform::rel(0x80B6_3C2C),
        crate::platform::rel(0x80AF_6190),
        None,
    );
}

/// Extracts the five-bit field at bits 12..16 of the spawn word at `+0x04`.
///
/// # Original
/// - Ghidra: `FUN_80af5d70` at `0x80AF5D70` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af5d70_FUN_80af5d70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor whose spawn flags live at `+0x04`.
///
/// # Returns
/// `(spawn >> 12) & 0x1F`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this + 4` must be readable.
///
/// # Confidence
/// high - the shift and mask are literal.
pub unsafe fn get_bits_params_80af5d70(this: usize) -> u32 {
    (FBase::at(this).params() >> 0xC) & 0x1F
}

/// Extracts the four-bit field at bits 8..12 of the spawn word at `+0x04`.
///
/// # Original
/// - Ghidra: `FUN_80af5d80` at `0x80AF5D80` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af5d80_FUN_80af5d80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor whose spawn flags live at `+0x04`.
///
/// # Returns
/// `(spawn >> 8) & 0xF`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this + 4` must be readable.
///
/// # Confidence
/// high - the shift and mask are literal.
pub unsafe fn get_bits_params_80af5d80(this: usize) -> u32 {
    (FBase::at(this).params() >> 8) & 0xF
}

/// Extracts the eight-bit field at bits 0..8 of the spawn word at `+0x04`.
///
/// # Original
/// - Ghidra: `FUN_80af5d90` at `0x80AF5D90` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af5d90_FUN_80af5d90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor whose spawn flags live at `+0x04`.
///
/// # Returns
/// `spawn & 0xFF`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this + 4` must be readable.
///
/// # Confidence
/// high - the mask is literal.
pub unsafe fn get_bits_params_80af5d90(this: usize) -> u32 {
    FBase::at(this).params() & 0xFF
}

/// Binds `g3d/test_lift.brres` and its `test_lift` node to the actor.
///
/// Resets the model holder at `+0x524`, allocates the `test_lift` resource,
/// stores it at `+0x540`, looks up the `test_lift` node by name and attaches it
/// through `0x8016A3A0`.
///
/// # Original
/// - Ghidra: `FUN_80af5da0` at `0x80AF5DA0` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af5da0_FUN_80af5da0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `daEnRotBlock_c` actor; resource slot at `+0x540`.
///
/// # Side effects
/// Allocates a resource, writes `+0x540` and binds the model holder at
/// `+0x544` to the holder at `+0x524`.
///
/// # Safety
/// `this` must be a live actor and the archive manager at `0x8042A038` open.
///
/// # Confidence
/// high - the two names, the offsets and the five call arguments are literal.
pub unsafe fn bind_test_lift_model_80af5da0(this: usize) {
    call5(
        FN_800690C0,
        (this + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let resource = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(0x80B6_3978), // "test_lift"
        crate::platform::rel(0x80B6_3964), // "g3d/test_lift.brres"
    );
    DaEnRotBlock::at(this).set_resource(resource);

    let mut node = crate::platform::GuestLocal::new( [call2(FN_80239E30, (this + DaEnRotBlock::OFFSET_RESOURCE) as u32, crate::platform::rel(0x80B6_3978))]);
    call6(
        FN_8016A3A0,
        (this + 0x544) as u32,
        node.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0x20,
        1,
        0,
    );
    call1(FN_800690E0, (this + 0x524) as u32);
}

/// Finds the player entry that matches the door's side byte at `+0x64C`.
///
/// Walks the two player tables `0x1A3` and `0x1A4` with `0x80162D50`, first
/// comparing the byte at `+0x39C` and then the byte at `+0x3E2`.
///
/// # Original
/// - Ghidra: `FUN_80af5e50` at `0x80AF5E50` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af5e50_FUN_80af5e50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - door actor; side byte at `+0x64C`.
///
/// # Returns
/// The matching entry address, or 0 when neither table contains one.
///
/// # Side effects
/// None; both callees are pure enumeration queries.
///
/// # Safety
/// Every entry returned by `0x80162D50` must be readable at the compared
/// offset for its table.
///
/// # Confidence
/// medium - the loop structure is literal; the identities of the two player
/// tables and of the compared bytes are inferred from the call shape.
pub unsafe fn find_matching_actor_80af5e50(this: usize) -> usize {
    let side = DaEnRotBlock::at(this).side();

    let mut entry = call2(FN_80162D50, 0x1A3, 0) as usize;
    while entry != 0 {
        if DaEnRotBlockEntry::at(entry).unk_39c() == side {
            return entry;
        }
        entry = call2(FN_80162D50, 0x1A3, entry as u32) as usize;
    }

    entry = call2(FN_80162D50, 0x1A4, 0) as usize;
    while entry != 0 {
        if DaEnRotBlockEntry::at(entry).unk_3e2() == side {
            return entry;
        }
        entry = call2(FN_80162D50, 0x1A4, entry as u32) as usize;
    }
    0
}

/// Records the found player and snapshots its position relative to the door.
///
/// Stores the player's identity word at `+0x640`, samples the door position
/// through `0x8006CED0`, and writes the two horizontal deltas at `+0x644` and
/// `+0x648` from the player position at `+0xAC`/`+0xB0`.
///
/// # Original
/// - Ghidra: `FUN_80af5ee0` at `0x80AF5EE0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af5ee0_FUN_80af5ee0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - door actor; deltas at `+0x644`/`+0x648`.
/// * `target` - player entry found by [`find_matching_actor_80af5e50`].
///
/// # Side effects
/// Writes `+0x640`, `+0x644` and `+0x648`; the sample buffer is stack-local.
///
/// # Safety
/// `target` must be readable at `+0xAC..+0xB4`; `this` must be writable at
/// `+0x640..+0x648`.
///
/// # Confidence
/// medium - the arithmetic and the two stores are literal; the direction of
/// the resulting deltas depends on the unknown `0x8006CED0` transform.
pub unsafe fn record_rot_block_target_80af5ee0(this: usize, target: usize) {
    DaEnRotBlock::at(this).set_target_id(ActUnk80af5d70Target::at(target).unk_0());

    let mut sample = crate::platform::GuestLocal::new( [0u32; 3]);
    call2(FN_8006CED0, sample.as_mut_ptr() as u32, this as u32);

    let sample_x = read_f32(sample.as_ptr() as usize);
    let sample_y = read_f32(sample.as_ptr() as usize + 4);
    DaEnRotBlock::at(this).set_radius_z(sample_y - DBaseActor::at(target).pos().y());
    DaEnRotBlock::at(this).set_radius_x(sample_x - DBaseActor::at(target).pos().x());
}

/// Deleting-destructor forwarder of the `daEnRotBlock_c` block.
///
/// # Original
/// - Ghidra: `FUN_80af62b0` at `0x80AF62B0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af62b0_FUN_80af62b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn call_interface_slot_18_80af62b0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second copy of the `daEnRotBlock_c` deleting-destructor forwarder.
///
/// # Original
/// - Ghidra: `FUN_80af62e0` at `0x80AF62E0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af62e0_FUN_80af62e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn call_interface_slot_24_80af62e0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// State-descriptor normaliser: resets the object, then optionally runs the
/// second-stage initialiser.
///
/// # Original
/// - Ghidra: `FUN_80af6190` at `0x80AF6190` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af6190_FUN_80af6190.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: state object; `0` is accepted and returned unchanged.
/// - `count`: positive selects the second-stage initialiser.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and, for a positive `count`,
/// `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live state object when non-zero.
///
/// # Confidence
/// high - the guard, the comma-operator call and the second call are literal.
pub unsafe fn delete_rot_block_state_80af6190(this: u32, count: u32) -> u32 {
    if this != 0 {
        call2(FN_8015F800, this, 0);
        if (count as i32) > 0 {
            call1(FN_802B9280, this);
        }
    }
    this
}
