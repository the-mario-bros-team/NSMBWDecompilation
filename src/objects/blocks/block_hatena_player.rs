//! `daEnBlockHatenaPlayer_c`: 12 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{BlockSoundQuery};
use crate::game::layouts::{ActUnk80a20130Delta};
use crate::game::layouts::{ActUnk80a20810};
use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DActorMultiState};
use crate::game::layouts::{DaEnBlockHatenaPlayer, DaEnBlockMain};
use crate::game::layouts::{DaEnBlockHatenaPlayerDelta};


/// Class-X per-frame step: runs the contact handler while the actor has not
/// reached state `3`, then the effect/scan step when a carrier is attached.
///
/// # Original
/// - Ghidra: `FUN_80a20e70` at `0x80A20E70` (76 bytes)
/// - Symbol: `daEnBlockHatenaPlayer_c::executeState_Wait()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a20e70_FUN_80a20e70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; state at `+0x6FC`, carrier at `+0x6F8`.
///
/// # Side effects
/// Calls [`resolve_hatena_contact_80a20bd0`] and, when a carrier is attached, `0x80A20900`.
///
/// # Safety
/// `this` must be a live class-X instance.
///
/// # Confidence
/// medium - the two guards and both calls are literal; `0x80A20900` is not
/// translated (its export carries GQR conversion artifacts).
pub unsafe fn execute_state_wait_80a20e70(this: usize) {
    if DaEnBlockHatenaPlayer::at(this).state() != 3 {
        crate::platform::in_frame(crate::platform::rel(0x80A2_0BD0u32), || resolve_hatena_contact_80a20bd0(this));
        if DaEnBlockHatenaPlayer::at(this).carrier() != 0 {
            call1(crate::platform::rel(EN58_FN_80A20900), this as u32);
        }
    }
}


/// Class-X allocating constructor: `0x708` bytes, base constructor, two
/// sub-objects and the class vtable.
///
/// # Original
/// - Ghidra: `FUN_80a20130` at `0x80A20130` (116 bytes)
/// - Symbol: `daEnBlockHatenaPlayer_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a20130_FUN_80a20130.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocation failed.
///
/// # Side effects
/// Allocates `0x708` zeroed bytes, runs the base constructor, initialises the
/// `+0x534` and `+0x698` sub-objects, writes the temporary vtable
/// `0x80301EA8` and then the class vtable `0x80B39054`, and clears the two
/// words at `+0x6BC`/`+0x6C0`.
///
/// # Safety
/// Must run on a PowerPC target (or ABI-compatible host) with the REL loaded;
/// the allocator and both sub-object initialisers must be callable.
///
/// # Confidence
/// high - the allocation size, both vtable stores and every sub-object offset
/// are literal. The base constructor is printed without arguments, so `this`
/// is passed explicitly and the call is marked `// inferred:`.
pub unsafe fn class_init_80a20130() -> usize {
    let actor = call1(FN_801628C0, 0x708) as usize;
    if actor != 0 {
        // inferred: `0x80094E80` is the shared enemy base constructor; the
        // export prints it with no arguments because `this` stays in r3.
        call1(FN_80094E80, actor as u32);
        platform::write_u32(actor + DBase::OFFSET_VPTR, EN58_VT_BASE);
        call1(FN_8007F7A0, (actor + 0x534) as u32);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(EN58_VT_CLASS_X));
        call1(FN_800145B0, (actor + 0x698) as u32);
        DaEnBlockHatenaPlayer::at(actor).set_unk_6bc(0);
        DaEnBlockHatenaPlayer::at(actor).set_unk_6c0(0);
    }
    actor
}

/// Scans the four local players and reports whether any of them is awake.
///
/// # Original
/// - Ghidra: `FUN_80a20770` at `0x80A20770` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a20770_FUN_80a20770.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `1` as soon as one player passes the vtable `+0xE0` test, `0` when all
/// four slots are empty or inactive.
///
/// # Side effects
/// Reads the player list through `0x8005FB90` and calls one method per live
/// player.
///
/// # Safety
/// Player objects and their class vtables must be valid while the scan runs.
///
/// # Confidence
/// medium - the loop bound (`3`, i.e. four slots) and the short-circuit are
/// literal; the method at vtable `+0xE0` is only known from its use elsewhere
/// in this file as an "actor is active" test.
pub unsafe fn check_any_player_slot_e0_80a20770() -> u32 {
    let mut index = 0i32;
    loop {
        let player = call1(FN_8005FB90, index as u32) as usize;
        if player != 0 {
            let active = platform::read_u32(platform::read_u32(player + DBase::OFFSET_VPTR) as usize + 0xE0) as usize;
            if call1(active, player as u32) != 0 {
                return 1;
            }
        }
        index += 1;
        if index > 3 {
            return 0;
        }
    }
}

/// Converts a two-float `(x, y)` delta into a 16-bit angle.
///
/// # Original
/// - Ghidra: `FUN_80a207e0` at `0x80A207E0` (44 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a207e0_FUN_80a207e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// - observed: `lfs f1,0x0(r4)` / `lfs f2,0x4(r4)`; `r3` is never read (the caller
///   at `0x80A2097C` passes the actor there).
///
/// # Arguments
/// * `_this` - unused receiver (`r3`).
/// * `delta` - two consecutive big-endian `f32` values (`r4`); only the first two
///   words are read.
///
/// # Returns
/// The angle in the engine's 16-bit turn units, sign-extended to `i32`.
///
/// # Side effects
/// None; `0x801611C0` is the pure angle helper already used by the wave-57
/// block.
///
/// # Safety
/// `delta` must be readable for eight bytes.
///
/// # Confidence
/// high - the two reads, the `double` ABI and the `short` truncation are
/// literal.
pub unsafe fn compute_delta_angle_80a207e0(_this: usize, delta: usize) -> i32 {
    let x = ActUnk80a20130Delta::at(delta).unk_0() as f64;
    let y = DaEnBlockHatenaPlayerDelta::at(delta).unk_4() as f64;
    (call2_f64_f64(FN_801611C0, x, y) as u16 as i16) as i32
}

/// Class-X dismiss/cleanup step: submits a shake request, stops the animation
/// dispatch and retires the actor.
///
/// # Original
/// - Ghidra: `FUN_80a20b10` at `0x80A20B10` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a20b10_FUN_80a20b10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; position at `+0xAC`, flags at `+0x68D`/`+0x694`,
///   dispatch object at `+0x6EC`, word at `+0x700`, holder at `+0x534`.
///
/// # Side effects
/// Writes a four-word request on the stack (position `x-8.0`, `y+8.0`, a
/// packed byte pair and a zero word), submits it through `0x80087F40`, stops
/// the `+0x6EC` dispatch in mode `3`, advances the `+0x534` holder and retires
/// the actor with `0x80064D10(this, 1)`.
///
/// # Safety
/// `this` must be a live class-X instance; the two contexts must be
/// initialised.
///
/// # Confidence
/// medium - every store and call is literal; the request layout is read from
/// the stack offsets (`-0x18..-0x8`) and the packed word is reconstructed from
/// the four byte stores.
pub unsafe fn break_hatena_player_block_80a20b10(this: usize) {
    let mut request = crate::platform::GuestLocal::new( [0u32; 4]);
    request[0] = (DBaseActor::at(this).pos().x() - read_f32(crate::platform::rel(EN58_DAT_80B2B75C))).to_bits();
    request[1] = (read_f32(crate::platform::rel(EN58_DAT_80B2B75C)) + DBaseActor::at(this).pos().y()).to_bits();
    request[2] = ((DaEnBlockMain::at(this).move_dir() as u32) << 24)
        | (1 << 16)
        | (1 << 8)
        | DaEnBlockMain::at(this).hit_player() as u32;
    request[3] = 0;
    call2(
        EN58_FN_80087F40,
        platform::read_u32(EN58_DAT_80429E18),
        request.as_mut_ptr() as u32,
    );
    call5(
        EN58_FN_800D0470,
        platform::read_u32(EN58_DAT_80429FC8),
        (this + 0x6EC) as u32,
        platform::read_u8(platform::read_u32(EN58_DAT_8042A1C8) as usize + 0x120E) as u32,
        3,
        DaEnBlockHatenaPlayer::at(this).unk_700(),
    );
    call1(FN_8007F950, (this + 0x534) as u32);
    call2(FN_80064D10, this as u32, 1);
}

/// Class-X contact handler: switches between the two idle clips and either
/// spawns a fresh instance or hands it to an existing carrier.
///
/// # Original
/// - Ghidra: `FUN_80a20bd0` at `0x80A20BD0` (400 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a20bd0_FUN_80a20bd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; dismiss flags at `+0x60C`, owner at `+0x394`, clip
///   selector on the class vtable `+0xD4`, bytes `+0x689`/`+0x68A`,
///   `+0x68D`, `+0x694`, dispatch object at `+0x6EC`, carrier at `+0x6F8`.
///
/// # Side effects
/// When any of the low four dismiss bits (`0x0E`) is set it jumps to the
/// dismiss path (byte `+0x68D = 3`, byte `+0x694 = 0xFF`, [`break_hatena_player_block_80a20b10`]).
/// Otherwise the owner's state object must answer the `0x80B6F868` test; the
/// one-byte mode from `0x800212C0` then picks clip `0x80352AF4` (mode 1, bytes
/// `2`/`0`) or `0x80352B34` (any other non-zero mode, bytes `1`/`1`), stops
/// the dispatch object, and either spawns through `0x80022600` or follows the
/// carrier through `0x80022080`.
///
/// # Safety
/// The `+0x394` chain and the class vtable must be valid; `this` writable.
///
/// # Confidence
/// medium - the guard, the two clip words, every store and both placement
/// calls are literal; the two stack structures are reconstructed from their
/// byte offsets, and the state identity test is inferred from the method pair
/// (vtable `+0x28` then `+0x14` against a descriptor word).
pub unsafe fn resolve_hatena_contact_80a20bd0(this: usize) {
    if (DaEnBlockMain::at(this).hit_mask() & 0xE) != 0 {
        DaEnBlockMain::at(this).set_move_dir(3);
        DaEnBlockMain::at(this).set_hit_player(0xFF);
        crate::platform::in_frame(crate::platform::rel(0x80A2_0B10u32), || break_hatena_player_block_80a20b10(this));
        return;
    }

    let owner = this + DActorMultiState::OFFSET_STATE_MGR;
    let getter = platform::read_u32(platform::read_u32(owner) as usize + 0x28) as usize;
    let state = call1(getter, owner as u32) as usize;
    let test = platform::read_u32(platform::read_u32(state) as usize + 0x14) as usize;
    if call2(test, state as u32, crate::platform::rel(EN58_STATE_X1)) == 0 {
        return;
    }

    let mode = call1(EN58_FN_800212C0, this as u32) as u8;
    if mode == 0 {
        return;
    }

    let set_clip = platform::read_u32(platform::read_u32(this + DBase::OFFSET_VPTR) as usize + 0xD4) as usize;
    if mode == 1 {
        call2(set_clip, this as u32, EN58_CLIP_A);
        DaEnBlockMain::at(this).set_foot_flags(2);
        DaEnBlockMain::at(this).set_unk_689(0);
    } else {
        call2(set_clip, this as u32, EN58_CLIP_B);
        DaEnBlockMain::at(this).set_foot_flags(1);
        DaEnBlockMain::at(this).set_unk_689(1);
    }

    call5(
        EN58_FN_800D0470,
        platform::read_u32(EN58_DAT_80429FC8),
        (this + 0x6EC) as u32,
        platform::read_u8(platform::read_u32(EN58_DAT_8042A1C8) as usize + 0x120E) as u32,
        0,
        DaEnBlockHatenaPlayer::at(this).unk_700(),
    );

    if DaEnBlockHatenaPlayer::at(this).carrier() == 0 {
        // observed: six-word stack block; word 3 carries one byte in its top
        // position, word 4 is the literal `1`, word 5 is zero.
        let mut spawn = crate::platform::GuestLocal::new( [0u32; 6]);
        spawn[0] = DBaseActor::at(this).pos().x().to_bits();
        spawn[1] = DBaseActor::at(this).pos().y().to_bits();
        spawn[2] = DBaseActor::at(this).pos().z().to_bits();
        spawn[3] = (DaEnBlockMain::at(this).hit_player() as u32) << 24;
        spawn[4] = 1;
        spawn[5] = 0;
        call2(EN58_FN_80022600, this as u32, spawn.as_mut_ptr() as u32);
    } else {
        call3(
            EN58_FN_80022080,
            this as u32,
            DaEnBlockHatenaPlayer::at(this).carrier(),
            DaEnBlockMain::at(this).unk_689() as u32,
        );
    }
}

/// Class-X state entry: either re-enters the idle descriptor or resets the
/// dissolve timer and the three velocity/offset vectors.
///
/// # Original
/// - Ghidra: `FUN_80a20d60` at `0x80A20D60` (204 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a20d60_FUN_80a20d60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; state at `+0x6FC`, carrier at `+0x6F8`, timer at
///   `+0x6A0`, flag word at `+0x604`.
///
/// # Side effects
/// Calls the class `+0xD4` set-clip method with `0x80B6F868` when the actor is
/// already in state `2` with no carrier. Otherwise it selects `0x80B6F8A8`,
/// writes timer `0x32`, state `3`, clears six words at `+0x6D4..+0x6DC` and
/// `+0x574..+0x57C`, and clears bit `0x100` (when `0x200` is clear) or bit
/// `0x200` (when it is set) in `+0x604`.
///
/// # Safety
/// The class vtable must be valid; `this` writable.
///
/// # Confidence
/// high - the guard, both descriptors, all six stores and the two mask cases
/// are literal.
pub unsafe fn enter_hatena_player_state_80a20d60(this: usize) {
    let set_clip = platform::read_u32(platform::read_u32(this + DBase::OFFSET_VPTR) as usize + 0xD4) as usize;
    if DaEnBlockHatenaPlayer::at(this).state() == 2 && DaEnBlockHatenaPlayer::at(this).carrier() == 0 {
        call2(set_clip, this as u32, crate::platform::rel(EN58_STATE_X1));
        return;
    }
    call2(set_clip, this as u32, crate::platform::rel(EN58_STATE_X2));
    DaEnBlockHatenaPlayer::at(this).set_state_timer(0x32);
    DaEnBlockHatenaPlayer::at(this).set_state(3);
    DaEnBlockHatenaPlayer::at(this).set_unk_6d4(0);
    DaEnBlockHatenaPlayer::at(this).set_unk_6d8(0);
    DaEnBlockHatenaPlayer::at(this).set_unk_6dc(0);
    DaEnBlockHatenaPlayer::at(this).set_unk_574(0);
    DaEnBlockHatenaPlayer::at(this).set_unk_578(0);
    DaEnBlockHatenaPlayer::at(this).set_unk_57c(0);
    let flags = DaEnBlockHatenaPlayer::at(this).flags();
    if (flags & 0x200) == 0 {
        DaEnBlockHatenaPlayer::at(this).set_flags(flags & 0xFFFF_FF7F);
    } else {
        DaEnBlockHatenaPlayer::at(this).set_flags(flags & 0xFFFF_FDFF);
    }
}

/// Class-Y deleting destructor: runs the base destructor, then frees the
/// allocation when the mode is positive.
///
/// # Original
/// - Ghidra: `FUN_80a21220` at `0x80A21220` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a21220_FUN_80a21220.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Object to tear down; may be null.
/// * `free_flag` - positive values free the allocation through `0x802B9280`.
///
/// # Returns
/// `this`, so a caller can chain the release.
///
/// # Side effects
/// Releases the animation/model holders through the base destructor
/// `0x8015F800` and, for a positive flag, returns the block to the heap.
///
/// # Safety
/// `this` must be a live instance or null.
///
/// # Confidence
/// high - the null test, the base call and the `> 0` free test are literal.
pub unsafe fn destroy_state_id_80a21220(this: usize, free_flag: i32) -> usize {
    if this != 0 {
        call2(FN_8015F800, this as u32, 0);
        if free_flag > 0 {
            call1(FN_802B9280, this as u32);
        }
    }
    this
}

/// Argument-swapping forwarder at `0x80A21340` (twin of `0x80A21370`).
///
/// # Original
/// - Ghidra: `FUN_80a21340` at `0x80A21340` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a21340_FUN_80a21340.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `first` - object whose embedded descriptor supplies the `r12` interface.
/// * `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything the target does; nothing local.
///
/// # Safety
/// Both values must be valid for `0x802DCBFC`.
///
/// # Confidence
/// low - the reshuffle is literal; the target's role is unknown.
pub unsafe fn call_interface_slot_18_80a21340(first: u32, second: u32) {
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second argument-swapping forwarder at `0x80A21370`.
///
/// # Original
/// - Ghidra: `FUN_80a21370` at `0x80A21370` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a21370_FUN_80a21370.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `first` - object whose embedded descriptor supplies the `r12` interface.
/// * `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything the target does; nothing local.
///
/// # Safety
/// Both values must be valid for `0x802DCBFC`.
///
/// # Confidence
/// low - the reshuffle is literal; the target's role is unknown.
pub unsafe fn call_interface_slot_24_80a21370(first: u32, second: u32) {
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

// --- 125i. `0x80A20810` radius vs 2-vector length predicate ------------------

/// Returns whether `radius` is longer than the two-component `vec`.
///
/// Both the radius and `vec` are pushed through the module's trig/sqrt pair:
/// `sqrt((r*cos)^2 + (r*sin)^2)` is `|radius|` and
/// `sqrt(x*x + y*y)` is `|vec|`; the result is the GT bit of their compare.
///
/// # Original
/// - Ghidra: `FUN_80a20810` at `0x80A20810` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a20810_FUN_80a20810.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `_this`: the incoming `r3` (the block; unread).
/// - `radius`: the incoming `f1`.
/// - `vec`: the incoming `r4`, two `f32` components.
/// - `angle`: the incoming `r5` low halfword, in 16-bit turn units.
///
/// # Returns
/// `true` when `|radius| > |vec|`, otherwise `false`.
///
/// # Side effects
/// None: no stores, only the four helper calls.
///
/// # Safety
/// `vec` must point at two readable `f32` values. `r3` is dead on entry, so the
/// published Ghidra prototype mis-assigns the arguments; the raw `f1`/`r4`/`r5`
/// staging is used here.
///
/// # Confidence
/// high - both sqrt calls, the `1/256` pre-scale and the CR0.GT return idiom
/// are literal in the export.
pub unsafe fn check_radius_exceeds_vector_80a20810(_this: usize, radius: f32, vec: *const f32, angle: i16) -> bool {
    let angle_units = (angle as u16) as f32 * read_f32(crate::platform::rel(W143_F32_80B2B764));
    let cos = w141_cos16(angle_units);
    let sin = w141_sin16(angle_units);
    let u = radius * cos;
    let v = radius * sin;
    let radius_length = w141_sqrtf(u * u + v * v);

    let x = platform::read_f32(vec as usize);
    let y = platform::read_f32(vec as usize + (1) * 4);
    let vector_length = w141_sqrtf(x * x + y * y);

    radius_length.abs() > vector_length.abs()
}

// --- 130b.6 `0x80A20900` four-player proximity damage emitter ---------------

/// Emits the `0x43B` proximity effect for every player inside the radius test.
///
/// The four players are gated by the `0x80429CA8` mask bit, resolved through
/// `0x8005F900`, and skipped when their class `+0xE0` slot returns non-zero.
/// The record handed to [`compute_delta_angle_80a207e0`]/[`check_radius_exceeds_vector_80a20810`] is
/// `{ |dx|, |dy|, px, py, pz }`; on a hit the body computes the planar distance,
/// spawns `0x43B` through `0x801995A0` with the `s16` distance, and then calls
/// `0x80196EB0` with `400.0` while the actor sits in `0x80352AF4` or
/// `0x80352B34` and with the measured distance otherwise.
///
/// # Original
/// - Ghidra: `FUN_80a20900` at `0x80A20900` (520 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a20900_FUN_80a20900.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the emitter; `+0xAC..+0xB4` centre, `+0x394` state holder.
///
/// # Side effects
/// Two effect requests per hit player; reads the player actors.
///
/// # Safety
/// The player table, both effect managers and the state holder must be live.
///
/// # Confidence
/// high - the mask test, the `400.0` radius, effect id `0x43B` and the two
/// state tokens are literal; the `s16` truncations are the two `fctiwz` folds.
pub unsafe fn play_proximity_sound_80a20900(this: usize) {
    let limit = read_f32(crate::platform::rel(0x80B2_B768));
    let mut bit: u8 = 1;

    for i in 0..4usize {
        if (bit & platform::read_u8(DAT_80429CA8)) != 0 {
            let player = call1(0x8005_F900, i as u32) as usize;
            if player != 0 {
                let vtable = platform::read_u32(player + DBase::OFFSET_VPTR) as usize;
                if call1(platform::read_u32(vtable + crate::game::vslot::DA_PL_BASE_IS_ITEM_KINOPIO) as usize, player as u32) == 0 {
                    let px = DBaseActor::at(player).pos().x();
                    let py = DBaseActor::at(player).pos().y();
                    // observed 0x80A20980, 0x80A209AC: loaded for each player.
                    let this_x = DBaseActor::at(this).pos().x();
                    let this_y = DBaseActor::at(this).pos().y();
                    let mut rec = crate::platform::GuestLocal::at_frame_unwritten(0x10, [0u32; 5]);
                    let base = rec.as_mut_ptr() as usize;
                    write_f32(base, (px - this_x).abs());
                    BlockSoundQuery::at(base).set_unk_4((py - this_y).abs());
                    BlockSoundQuery::at(base).set_unk_8(px);
                    BlockSoundQuery::at(base).set_unk_c(py);
                    BlockSoundQuery::at(base).set_unk_10(DBaseActor::at(player).pos().z().to_bits());

                    let angle =
                        crate::platform::in_frame(crate::platform::rel(0x80A2_07E0u32), || {
                            compute_delta_angle_80a207e0(this, base)
                        }) as i16;
                    if crate::platform::in_frame(crate::platform::rel(0x80A2_0810u32), || {
                        check_radius_exceeds_vector_80a20810(
                            this,
                            limit,
                            rec.as_ptr() as *const f32,
                            angle,
                        )
                    }) {
                        let squared =
                            read_f32(base) * read_f32(base) + BlockSoundQuery::at(base).unk_4() * BlockSoundQuery::at(base).unk_4();
                        let distance = (call1_f64_ret_f64(0x802B_E470, squared as f64) as f32).abs();

                        let handle = call1(0x8006_9530, i as u32);
                        // observed 0x80A20A0C, 0x80A20A14: the id and the sound
                        // object are loaded before the position conversion.
                        let sound_id = ActUnk80a20810::at(this).unk_0();
                        let sound_object = platform::read_u32(DAT_80429D60);
                        let mut packed = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
                        call2(
                            0x8006_A4B0,
                            packed.as_mut_ptr() as usize as u32,
                            (this + DBaseActor::OFFSET_POS) as u32,
                        );
                        call6(
                            0x8019_95A0,
                            sound_object,
                            0x43B,
                            sound_id,
                            packed.as_ptr() as usize as u32,
                            (distance as i32 as i16) as u32,
                            handle,
                        );

                        let param = if w111_has_state(this, 0x8035_2AF4)
                            || w111_has_state(this, 0x8035_2B34)
                        {
                            limit
                        } else {
                            distance
                        };
                        call2(
                            0x8019_6EB0,
                            platform::read_u32(DAT_8042A488),
                            (param as i32 as i16) as u32,
                        );
                    }
                }
            }
        }
        bit <<= 1;
    }
}
