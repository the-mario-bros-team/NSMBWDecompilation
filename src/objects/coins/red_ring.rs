//! `daEnRedRing_c`: 14 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{FBase};
use crate::game::enemies::*;
use crate::game::layouts::{DActorMultiState, DBaseActor, DEn};
use crate::game::layouts::{DaEnRedRing};
use crate::game::layouts::{DaEnRedRingSlot};


/// Copies the red-ring actor's `+0x544` matrix into the effect record at
/// `+0x6C8`.
///
/// The 52-byte stack scratch (`0x80168180` writes a 3x4 matrix) is filled from
/// the holder and then handed to `0x8016F130`, which writes the 28-byte copy
/// the effect record keeps.
///
/// # Original
/// - Ghidra: `FUN_80af01e0` at `0x80AF01E0` (68 bytes)
/// - Symbol: `daEnRedRing_c::UNDEF_80A92E80()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af01e0_FUN_80af01e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: object with the holder at `+0x544` and the record at `+0x6C8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the 28-byte matrix copy at `+0x6C8`.
///
/// # Safety
/// The holder must be initialised; the record must be writable.
///
/// # Confidence
/// high - both calls and the buffer size are literal.
pub unsafe fn undef_80_a92_e80(actor: usize) {
    let mut matrix = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 13]);
    call3(
        FN_80168180,
        (actor + 0x544) as u32,
        0,
        matrix.as_mut_ptr() as u32,
    );
    call2(
        FN_8016F130,
        matrix.as_mut_ptr() as u32,
        (actor + 0x6C8) as u32,
    );
}

/// Reports whether a player is inside the red-ring actor's collection box.
///
/// The two words at the player's slot are the cached offsets written by
/// [`refresh_ring_player_offsets_80af02c0`]. The test is `|x| <= 16.0` and `|y| <= 24.0`; the export
/// expresses the second half through `countLeadingZeros(flag) >> 5`, which is
/// exactly the boolean negation of the strict `>` comparison.
///
/// # Original
/// - Ghidra: `FUN_80af0230` at `0x80AF0230` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af0230_FUN_80af0230.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: red-ring actor.
/// - `player_index`: slot 0..3.
///
/// # Returns
/// `1` when the player is inside both bands, otherwise `0`.
///
/// # Side effects
/// None beyond the `0x8005F900` player query.
///
/// # Safety
/// The slot and the player query must be valid.
///
/// # Confidence
/// high - the two constants, the slot stride and the comparison are literal.
pub unsafe fn check_ring_collect_box_80af0230(actor: usize, player_index: u32) -> u32 {
    call1(FN_8005F900, player_index);
    let slot = actor + player_index as usize * 8;

    // 0x80B312AC = 16.0 (x band), 0x80B312B0 = 24.0 (y band).
    let entry = DaEnRedRingSlot::at(slot);
    // Both tests reject only GT, so unordered coordinates pass.
    if entry.unk_688().abs() > read_f32(crate::platform::rel(0x80B3_12AC))
        || entry.unk_68c().abs() > read_f32(crate::platform::rel(0x80B3_12B0))
    {
        0
    } else {
        1
    }
}

/// Refreshes the cached offset pair of one player slot.
///
/// When the player exists, the actor's ground position
/// (`0x8006CED0`, two floats) and the player's are sampled; the absolute
/// value of the player's first component minus the actor's is stored at
/// `+0x688`, and the second component's difference at `+0x68C`. Without a
/// player both words are set to the sentinel `1000000.0` (`0x80B312B4`).
///
/// # Original
/// - Ghidra: `FUN_80af02c0` at `0x80AF02C0` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af02c0_FUN_80af02c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: red-ring actor.
/// - `player_index`: slot 0..3.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the two floats at the slot's `+0x688`/`+0x68C`.
///
/// # Safety
/// A non-zero player pointer must be a live player object.
///
/// # Confidence
/// medium - every read, constant and store is literal; the absolute value at
/// `0x80101AA0` is documented as such in this file, and the reason for it is
/// not established by the export.
pub unsafe fn refresh_ring_player_offsets_80af02c0(actor: usize, player_index: u32) {
    let player = call1(FN_8005F900, player_index);
    let slot = actor + player_index as usize * 8;

    if player == 0 {
        let sentinel = platform::read_u32(crate::platform::rel(0x80B3_12B4)); // 1000000.0
        DaEnRedRingSlot::at(slot as usize).set_unk_688(f32::from_bits(sentinel));
        DaEnRedRingSlot::at(slot as usize).set_unk_68c(f32::from_bits(sentinel));
    } else {
        // observed 0x80AF02F0/0x80AF02FC: both slots are 12 bytes (`+0/+4/+8`
        // stores by 0x8006CED0) with the y terms read at `0x18`/`0xC`.
        let mut player_position = crate::platform::GuestLocal::at_frame_unwritten(0x14, [0f32; 3]);
        let mut actor_position = crate::platform::GuestLocal::at_frame_unwritten(8, [0f32; 3]);
        call2(
            FN_8006CED0,
            player_position.as_mut_ptr() as u32,
            player,
        );
        call2(
            FN_8006CED0,
            actor_position.as_mut_ptr() as u32,
            actor as u32,
        );
        let absolute = call1_f64_ret_f64(FN_80101AA0, player_position[0] as f64);
        DaEnRedRingSlot::at(slot as usize).set_unk_688(absolute as f32 - actor_position[0]);
        DaEnRedRingSlot::at(slot as usize).set_unk_68c(player_position[1] - actor_position[1]);
    }
}

/// Binds the red-ring actor's `red_ring` animation.
///
/// The body looks the `red_ring` node up on the `+0x540` model record, binds
/// it into the `+0x584` holder against the `+0x544` holder, applies a `0.0`
/// blend (`0x80169F80`) and a `1.0` rate (`0x801680E0`), then resets the
/// `+0x5C0` collision/animation object and applies the `1.0` blend to it.
///
/// # Original
/// - Ghidra: `FUN_80af03a0` at `0x80AF03A0` (156 bytes)
/// - Symbol: `daEnRedRing_c::initializeState_Wait()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af03a0_FUN_80af03a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: red-ring actor with the model record `+0x540` and the three
///   holders `+0x544`, `+0x584`, `+0x5C0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds the clip into two holders and resets a third object.
///
/// # Safety
/// The model record and all three holders must be initialised.
///
/// # Confidence
/// high - the name literal, the two blend constants and every call are
/// literal.
pub unsafe fn initialize_state_wait_80af03a0(actor: usize) {
    let mut node = crate::platform::GuestLocal::new( [0u32; 1]);
    node[0] = call2(FN_8023A0B0, (actor + DaEnRedRing::OFFSET_UNK_540) as u32, crate::platform::rel(0x80B6_2360)); // "red_ring"
    call4(
        FN_801651F0,
        (actor + 0x584) as u32,
        (actor + 0x544) as u32,
        node.as_ptr() as u32,
        0,
    );
    // 0x80B312A0 = 0.0, 0x80B3129C = 1.0.
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(0x80B3_12A0)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(0x80B3_129C)) as f64,
        (actor + 0x584) as u32,
    );
    call3(FN_80167B60, (actor + 0x5C0) as u32, 0, 0);
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(0x80B3_129C)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x5C0) as u32,
    );
}

/// Emits the red-ring actor's ambient effect and forwards its side flag.
///
/// The body calls `0x800B1100(x, y, word at 0x80429F30, byte at
/// 0x8042A1C8+0x120E, 1)` with the actor's x/y position, then calls the
/// `0x80AF0370` code label when the byte at `+0x355` is non-zero. That label's
/// export is a `halt_baddata` stub, so its body is not reconstructed and the
/// call stays an address.
///
/// # Original
/// - Ghidra: `FUN_80af0440` at `0x80AF0440` (96 bytes)
/// - Symbol: `daEnRedRing_c::finalizeState_Wait()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af0440_FUN_80af0440.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: red-ring actor with position `+0xAC..+0xB4` and side byte
///   `+0x355`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the effect emitter and maybe `0x80AF0370`.
///
/// # Safety
/// The two `main.dol` globals and the emitter must be valid.
///
/// # Confidence
/// medium - the five arguments and the guard are literal; the callee at
/// `0x80AF0370` cannot be reconstructed, and the role of the two globals is
/// inferred from the emission call.
pub unsafe fn finalize_state_wait(actor: usize) {
    call5_f64x2(
        FN_800B1100,
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x() as f64,
        crate::game::layouts::DBaseActor::at(actor as usize).pos().y() as f64,
        platform::read_u32(DAT_80429F30),
        platform::read_u8(platform::read_u32(DAT_8042A1C8) as usize + 0x120E) as u32,
        1,
    );
    if DaEnRedRing::at(actor).unk_355() != 0 {
        // unknown: 0x80AF0370 is the halt_baddata export, not translated.
        call1(crate::platform::rel(0x80AF_0370), actor as u32);
    }
}

/// Runs the red-ring actor's four-player collection scan.
///
/// The owner is the incoming `r3` (`mr r27,r3`). The body advances
/// the `+0x544` holder and the `+0x5C0` object, binds the
/// `Wm_ob_redringkira` effect into the `+0x6D8` sub-object, then walks the
/// four player slots: for a live, active, unshielded player it saves the old
/// offsets, refreshes them with [`refresh_ring_player_offsets_80af02c0`] and, when
/// [`check_ring_collect_box_80af0230`] reports a hit, plays sound `0xB6`, spawns
/// `Wm_ob_redringget`, switches the class to the `0x80B77890` state record and
/// advances the `+0x394` object before leaving the loop.
///
/// # Original
/// - Ghidra: `FUN_80af04a0` at `0x80AF04A0` (364 bytes)
/// - Symbol: `daEnRedRing_c::executeState_Wait()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af04a0_FUN_80af04a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`); the image reads the owner from
///   the incoming `r3` (`lwz r12,0x544(r3)`, `mr r27,r3`).
///
/// # Arguments
/// * `actor` - red-ring actor; the incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances two holders, binds an effect, plays a sound, spawns an effect,
/// changes the actor state and writes the four slot pairs.
///
/// # Safety
/// `actor`, the `+0x60` vtable, the `+0x6D8` sub-object and every player object
/// must be valid.
///
/// # Confidence
/// high - the loop bounds, both mask tests, the two distance helpers, the
/// sound id and the two state records are literal.
pub unsafe fn execute_state_wait_80af04a0(actor: usize) {
    invoke_slot(actor + 0x544, 0x1C);
    invoke_slot(actor + 0x5C0, 0x14);

    // Six-argument slot: (sub-object, name, 0, record, 0, 0).
    let sub = actor + 0x6D8;
    let sub_vtable = FBase::at(sub as usize).id() as usize;
    call6(
        platform::read_u32(sub_vtable + DBaseActor::OFFSET_MATRIX + 0x24) as usize,
        sub as u32,
        crate::platform::rel(0x80B6_237C), // "Wm_ob_redringkira"
        0,
        (actor + 0x6C8) as u32,
        0,
        0,
    );

    for index in 0..4u32 {
        let player = call1(FN_8005F900, index);
        if player != 0
            && ((platform::read_u8(DAT_80429CA8) as u32) & ((1u64 << ((index & 0xFF) & 63)) as u32)) != 0
            && call2(FN_80056CF0, player, 4) == 0
        {
            let slot = actor + index as usize * 8;
            DaEnRedRingSlot::at(slot).set_unk_6a8(DaEnRedRingSlot::at(slot as usize).unk_688().to_bits());
            DaEnRedRingSlot::at(slot).set_unk_6ac(DaEnRedRingSlot::at(slot as usize).unk_68c().to_bits());
            crate::platform::in_frame(crate::platform::rel(0x80AF_02C0u32), || refresh_ring_player_offsets_80af02c0(actor, index));
            if crate::platform::in_frame(crate::platform::rel(0x80AF_0230u32), || check_ring_collect_box_80af0230(actor, index)) != 0 {
                call3(FN_80195380, platform::read_u32(DAT_8042A488), 0xB6, 1);
                call5(
                    FN_8016C890,
                    crate::platform::rel(0x80B6_2390), // "Wm_ob_redringget"
                    0,
                    (actor + 0x6C8) as u32,
                    0,
                    0,
                );
                let class_vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
                call2(
                    DBaseActor::at(class_vtable).center_offset().y().to_bits() as usize,
                    actor as u32,
                    crate::platform::rel(0x80B7_7890),
                );
                invoke_slot(actor + DActorMultiState::OFFSET_STATE_MGR, 0x1C);
                break;
            }
        }
    }
}

/// Steps the red-ring actor's proximity/angle animation.
///
/// The `+0x544` and `+0x5C0` holders advance first. The `+0xDC` triple then
/// shrinks by `0.03515625` (`0x80B312B8`) until it reaches `0.0`
/// (`0x80B312A0`); while it is above zero the `+0x102` angle advances by
/// `+0x6D4`, and when the `+0x500` lock word is zero the step is re-armed from
/// the per-side byte table (`0x8042C1A0`) scaled by `0x300`. Once the triple
/// reaches zero the actor switches to the `0x80B77890` state record and
/// advances the `+0x394` object.
///
/// # Original
/// - Ghidra: `FUN_80af0660` at `0x80AF0660` (248 bytes)
/// - Symbol: `daEnRedRing_c::executeState_Vanish()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af0660_FUN_80af0660.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: red-ring actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `+0xDC..+0xE4` triple, the `+0x102` angle and `+0x6D4` step, and
/// may switch the state record.
///
/// # Safety
/// The two holders, the `+0x394` object and the byte table must be valid.
///
/// # Confidence
/// high - the constants, the two branches and the table scaling are literal.
pub unsafe fn execute_state_vanish_80af0660(actor: usize) {
    invoke_slot(actor + 0x544, 0x1C);
    invoke_slot(actor + 0x5C0, 0x14);

    let next = crate::game::layouts::DBaseActor::at(actor as usize).scale().x() - read_f32(crate::platform::rel(0x80B3_12B8)); // 0.03515625
    if read_f32(crate::platform::rel(0x80B3_12A0)) <= next {
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(next);
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(next);
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(next);
        let step = DaEnRedRing::at(actor).unk_6d4();
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y(((crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16).wrapping_add(step)) as i16);
        if DEn::at(actor).timer_0() == 0 {
            // observed: the signed table byte is scaled by 0x300 and truncated
            // to a 16-bit angle before the 0x8015F340 call.
            let side = crate::game::layouts::DActor::at(actor as usize).facing() ^ 1;
            let signed = platform::read_u8(DAT_8042C1A0 + side as usize) as i8 as i32;
            let delta = signed.wrapping_mul(0x300) as i16 as i32;
            call3(FN_8015F340, (actor + DaEnRedRing::OFFSET_UNK_6D4) as u32, delta as u32, 0x20);
        }
    } else {
        let class_vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            DBaseActor::at(class_vtable).center_offset().y().to_bits() as usize,
            actor as u32,
            crate::platform::rel(0x80B7_7890),
        );
        invoke_slot(actor + DActorMultiState::OFFSET_STATE_MGR, 0x1C);
    }
}

// --- 137c.3 `0x80AF0370` `daEnRedRing_c` 60-frame rumble start --------------

/// Starts a 60-frame rumble on the player whose 1-based port byte is `+0x355`.
///
/// The byte is decremented to the 0-based port the helper wants and the mask
/// pointer is read through `0x8042A078` (a pointer to a two-word table, not the
/// table itself). The seven-register request is `(mask, port, 60, 1, 0, 1, 0)`.
///
/// # Original
/// - Ghidra: `FUN_80af0370` at `0x80AF0370` (44 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af0370_FUN_80af0370.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the ring actor; `+0x355` is the 1-based port/player index.
///
/// # Side effects
/// Tail-branches to `0x800E41C0`; the export is a bare `halt_baddata` because of
/// that branch, not because the body is missing.
///
/// # Safety
/// The pointer at `0x8042A078` must reference two live mask words.
///
/// # Confidence
/// high - all eleven words are decoded and every register value is a literal
/// except the runtime mask pointer.
pub unsafe fn start_ring_rumble_80af0370(this: usize) {
    // observed: `lbz r4,0x355(r3)` / `addi r0,r4,-1` / `rlwinm r4,r0,0,24,31`.
    let port = DaEnRedRing::at(this).unk_355().wrapping_sub(1);
    // observed: `lis r6,0x8043` / `lwz r3,-0x5F88(r6)`.
    let mask = platform::read_u32(W155_PTR_8042A078);
    let _ = platform::call7(FN_800E41C0, mask, port as u32, 60, 1, 0, 1, 0);
}


/// Deleting destructor of the `obj_coin` red-coin actor.
///
/// Calls the engine destructor `0x8015F800(this, 0)` and, for a positive mode,
/// also `0x802B9280`. The original returns its argument, the usual destructor
/// convention.
///
/// # Original
/// - Ghidra: `FUN_80af0b70` at `0x80AF0B70` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af0b70_FUN_80af0b70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: object to destroy; `0` is accepted.
/// - `mode`: `> 0` also frees the storage.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs the engine destructor, maybe frees the object.
///
/// # Safety
/// `this` must be null or a live instance.
///
/// # Confidence
/// high - the guard, both calls and the return are literal.
pub unsafe fn destroy_state_id_80af0b70(this: usize, mode: u32) -> usize {
    if this != 0 {
        call2(FN_8015F800, this as u32, 0);
        if (mode as i32) > 0 {
            call1(FN_802B9280, this as u32);
        }
    }
    this
}

/// 48-byte argument-swapping forwarder of the red-coin descriptor skeleton.
///
/// # Original
/// - Ghidra: `FUN_80af0c90` at `0x80AF0C90` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af0c90_FUN_80af0c90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: word passed as its first and second arguments.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` does to the object.
///
/// # Safety
/// Both arguments must be valid for `0x802DCBFC`.
///
/// # Confidence
/// high - the call and the argument order are literal; the role of the two
/// words is not established by the export.
pub unsafe fn call_interface_slot_18_80af0c90(first: u32, second: u32) {
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second 48-byte argument-swapping forwarder of the same skeleton.
///
/// Byte-for-byte identical to [`call_interface_slot_18_80af0c90`]; the class registers both as two
/// different virtual slots.
///
/// # Original
/// - Ghidra: `FUN_80af0cc0` at `0x80AF0CC0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af0cc0_FUN_80af0cc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: word passed as its first and second arguments.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` does to the object.
///
/// # Safety
/// Both arguments must be valid for `0x802DCBFC`.
///
/// # Confidence
/// high - the call and the argument order are literal.
pub unsafe fn call_interface_slot_24_80af0cc0(first: u32, second: u32) {
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}


/// Places the red-ring actor's two effect holders from its world position.
///
/// The body copies the position and the three `u16` angles, rotates the
/// position by them (`0x80064AF0`), builds the matrix at `+0x7C`
/// (`0x801C0BD0`), writes the pitch/yaw/roll components and commits the matrix
/// plus the `+0xDC` scale vector to the `+0x544` holder. It then copies that
/// matrix into the effect record at `+0x6C8` through [`undef_80_a92_e80`] and
/// repeats the whole sequence for the `+0x5EC` holder with the position
/// lowered by `20.0` (`0x80B312A8`).
///
/// # Original
/// - Ghidra: `FUN_80af0010` at `0x80AF0010` (336 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af0010_FUN_80af0010.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: red-ring actor with position `+0xAC`, angles `+0x100`, matrix
///   `+0x7C` and holders `+0x544`/`+0x5EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the matrix and both holders, and the 52-byte copy at `+0x6C8`.
///
/// # Safety
/// Both holders and the `+0x544` matrix must be initialised, and every helper
/// must be callable on the target.
///
/// # Confidence
/// high - the field reads, the two matrix builds and every call are literal;
/// only the direction convention of `0x80064AF0` is taken from its existing
/// use elsewhere in this file.
pub unsafe fn place_red_ring_holders_80af0010(actor: usize) {
    let mut position = crate::platform::GuestLocal::at_frame(0x1C, [
        DBaseActor::at(actor).pos().x(),
        DBaseActor::at(actor).pos().y(),
        DBaseActor::at(actor).pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::at_frame(0x14, [
        DBaseActor::at(actor).angle().x() as u16,
        DBaseActor::at(actor).angle().y() as u16,
        DBaseActor::at(actor).angle().z() as u16,
    ]);
    call2(
        FN_80064AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
    );
    call4_f64_f64_f64(
        FN_801C0BD0,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );

    // observed: the export writes angle 1 (pitch), angle 0 (yaw), then angle 2
    // (roll), each through a pointer to one `u16`.
    let mut pitch = crate::platform::GuestLocal::at_frame(0x10, [angles[1]]);
    call2(FN_8016EDD0, (actor + DBaseActor::OFFSET_MATRIX) as u32, pitch.as_mut_ptr() as u32);
    let mut yaw = crate::platform::GuestLocal::at_frame(0xC, [angles[0]]);
    call2(FN_8016ECB0, (actor + DBaseActor::OFFSET_MATRIX) as u32, yaw.as_mut_ptr() as u32);
    let mut roll = crate::platform::GuestLocal::at_frame(8, [angles[2]]);
    call2(FN_8016EEF0, (actor + DBaseActor::OFFSET_MATRIX) as u32, roll.as_mut_ptr() as u32);

    call2(FN_8016A170, (actor + 0x544) as u32, (actor + DBaseActor::OFFSET_MATRIX) as u32);
    call2(FN_8016A150, (actor + 0x544) as u32, (actor + DBaseActor::OFFSET_SCALE) as u32);
    call2(FN_8016A1A0, (actor + 0x544) as u32, 0);
    platform::in_frame(crate::platform::rel(0x80AF_01E0u32), || undef_80_a92_e80(actor));

    let mut position = crate::platform::GuestLocal::at_frame(0x1C, [
        DBaseActor::at(actor).pos().x(),
        DBaseActor::at(actor).pos().y(),
        DBaseActor::at(actor).pos().z(),
    ]);
    call2(FN_80064AF0, position.as_mut_ptr() as u32, 0);
    call4_f64_f64_f64(
        FN_801C0BD0,
        position[0] as f64,
        position[1] as f64,
        // 0x80B312A8 = 20.0: the effect sits twenty units below the actor.
        (position[2] - read_f32(crate::platform::rel(0x80B3_12A8))) as f64,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );
    call2(FN_8016A170, (actor + DaEnRedRing::OFFSET_UNK_5EC) as u32, (actor + DBaseActor::OFFSET_MATRIX) as u32);
    call2(FN_8016A150, (actor + DaEnRedRing::OFFSET_UNK_5EC) as u32, (actor + DBaseActor::OFFSET_SCALE) as u32);
    call2(FN_8016A1A0, (actor + DaEnRedRing::OFFSET_UNK_5EC) as u32, 0);
}

/// Advances the red-ring actor's two animation holders and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_80af0160` at `0x80AF0160` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af0160_FUN_80af0160.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: object with the two holders at `+0x544` and `+0x5EC`.
///
/// # Returns
/// Always `1`, so the state machine keeps the actor alive.
///
/// # Side effects
/// Calls vtable slot `+0x14` of both holders.
///
/// # Safety
/// Both holders must be initialised and expose a callable slot `+0x14`.
///
/// # Confidence
/// high - both virtual calls and the constant return are literal.
pub unsafe fn call_members_544_and_5ec_slot_14_80af0160(actor: usize) -> u32 {
    invoke_slot(actor + 0x544, 0x14);
    invoke_slot(actor + DaEnRedRing::OFFSET_UNK_5EC, 0x14);
    1
}

/// `red_ring` actor constructor.
///
/// # Original
/// - Ghidra: `FUN_80aefcf0` at `0x80AEFCF0` (600 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aefcf0_FUN_80aefcf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor being constructed; model holder `+0x540`, ring holders
///   `+0x544`/`+0x5C0`/`+0x584`, fog holders `+0x5EC`/`+0x630`/`+0x65C`.
///
/// # Side effects
/// Loads `g3d/red_ring.brres`, binds the `red_ring` and `red_ring_fog` node,
/// material and clip triples, and commits the 32-byte holder at `+0x524`.
///
/// # Safety
/// The archive handle at `0x8042A038` and the model/archive managers must be
/// live.
///
/// # Confidence
/// high - all seven names are in-REL strings and every call argument order is
/// literal in the export.
pub unsafe fn bind_red_ring_model_80aefcf0(this: usize) {
    call5(
        W129_FN_800690C0,
        (this + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(W129_PTR_80377C48),
        0,
        0x20,
    );

    let archive = platform::read_u32(W129_PTR_8042A038);
    let model = call3(
        W129_FN_800DF180,
        archive + 4,
        crate::platform::rel(W129_STR_RED_RING),
        crate::platform::rel(W129_STR_RED_RING_BRRES),
    );
    DaEnRedRing::at(this).set_unk_540(model);

    let mut ring = crate::platform::GuestLocal::new([call2(
        W129_FN_80239E30,
        (this + DaEnRedRing::OFFSET_UNK_540) as u32,
        crate::platform::rel(W129_STR_RED_RING),
    )]);
    call6(
        W129_FN_80169D90,
        (this + 0x544) as u32,
        ring.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0x224,
        1,
        0,
    );
    call1(W129_FN_80064BF0, (this + 0x544) as u32);

    let mut ring_anim = crate::platform::GuestLocal::new([call2(
        W129_FN_8023A0B0,
        (this + DaEnRedRing::OFFSET_UNK_540) as u32,
        crate::platform::rel(W129_STR_RED_RING),
    )]);
    call5(
        W129_FN_801650D0,
        (this + 0x584) as u32,
        ring.as_ptr() as u32,
        ring_anim.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0,
    );
    let ring_material = call2(W129_FN_8023A270, (this + DaEnRedRing::OFFSET_UNK_540) as u32, crate::platform::rel(W129_STR_RED_RING));
    DaEnRedRing::at(this).set_unk_5bc(ring_material);
    let mut material = crate::platform::GuestLocal::new([ring_material]);
    call6(
        W129_FN_80167420,
        (this + 0x5C0) as u32,
        ring.as_ptr() as u32,
        material.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0,
        1,
    );
    let mut word = crate::platform::GuestLocal::new([DaEnRedRing::at(this).unk_5bc()]);
    call5(
        W129_FN_80167800,
        (this + 0x5C0) as u32,
        (this + 0x544) as u32,
        word.as_mut_ptr() as u32,
        0,
        0,
    );

    // 0x80AEFE10: the fog sub-object, same shape with `0x32C`/`+0x630`.
    let mut fog = crate::platform::GuestLocal::new([call2(
        W129_FN_80239E30,
        (this + DaEnRedRing::OFFSET_UNK_540) as u32,
        crate::platform::rel(W129_STR_RED_RING_FOG),
    )]);
    call6(
        W129_FN_80169D90,
        (this + DaEnRedRing::OFFSET_UNK_5EC) as u32,
        fog.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0x32C,
        1,
        0,
    );
    call1(W129_FN_80064BF0, (this + DaEnRedRing::OFFSET_UNK_5EC) as u32);
    let fog_material = call2(
        W129_FN_8023A270,
        (this + DaEnRedRing::OFFSET_UNK_540) as u32,
        crate::platform::rel(W129_STR_RED_RING_FOG),
    );
    DaEnRedRing::at(this).set_unk_62c(fog_material);
    let mut material = crate::platform::GuestLocal::new([fog_material]);
    call6(
        W129_FN_80167420,
        (this + 0x630) as u32,
        fog.as_ptr() as u32,
        material.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0,
        1,
    );
    let mut word = crate::platform::GuestLocal::new([DaEnRedRing::at(this).unk_62c()]);
    call5(
        W129_FN_80167800,
        (this + 0x630) as u32,
        (this + DaEnRedRing::OFFSET_UNK_5EC) as u32,
        word.as_mut_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        W129_FN_80169F80,
        read_f32(crate::platform::rel(W129_DAT_80B3129C)) as f64,
        (this + DaEnRedRing::OFFSET_UNK_5EC) as u32,
        (this + 0x630) as u32,
    );

    let mut fog_clip = crate::platform::GuestLocal::new([call2(
        W129_FN_8023A190,
        (this + DaEnRedRing::OFFSET_UNK_540) as u32,
        crate::platform::rel(W129_STR_RED_RING_FOG),
    )]);
    call6(
        W129_FN_80165C30,
        (this + 0x65C) as u32,
        fog.as_ptr() as u32,
        fog_clip.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0,
        1,
    );
    call5(
        W129_FN_80165FD0,
        (this + 0x65C) as u32,
        (this + DaEnRedRing::OFFSET_UNK_5EC) as u32,
        fog_clip.as_ptr() as u32,
        0,
        0,
    );
    let vtable = DaEnRedRing::at(this).unk_5ec() as usize;
    let _ = call2(
        platform::read_u32(vtable + 0x18) as usize,
        (this + DaEnRedRing::OFFSET_UNK_5EC) as u32,
        (this + 0x65C) as u32,
    );
    call3_f64(
        W129_FN_80166310,
        read_f32(crate::platform::rel(W129_DAT_80B3129C)) as f64,
        (this + 0x65C) as u32,
        0,
    );

    call1(W129_FN_800690E0, (this + 0x524) as u32);
}
