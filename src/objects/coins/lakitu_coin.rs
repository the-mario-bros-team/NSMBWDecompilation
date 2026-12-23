//! `daEnCoinJugem_c`: 8 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DaEnCoinJugemUnk8d0};
use crate::game::layouts::{ActUnk80a441e0};
use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DaEnCoinJugem};
use crate::game::layouts::{DaEnCoinJugemBase, DaEnCoinJugemSource};


/// Emits the `Wm_ob_coin` effect and runs the four-stage teardown of the actor.
///
/// # Original
/// - Ghidra: `FUN_80a442d0` at `0x80A442D0` (208 bytes)
/// - Symbol: `daEnCoinJugem_c::executeState_Jugemthrow()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a442d0_FUN_80a442d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the retiring actor; `+0x534` is the collision block, `+0x8D0` the
///   effect emitter whose slot `+0xA0` is dispatched.
///
/// # Side effects
/// Refreshes the collision block, runs the two shared steps, spawns the coin
/// effect at `y + 8.0` when bit 0 of `0x80027B00` is clear, then runs the three
/// teardown steps and releases the collision block.
///
/// # Safety
/// The actor, its `+0x534` block and its `+0x8D0` emitter must be live.
///
/// # Confidence
/// high - the gate bit, the three position components, the effect name, the
/// `+0xA0` slot and the five tail calls are literal.
pub unsafe fn execute_state_jugemthrow(this: usize) {
    let _ = call1(W134_FN_8007F950, (this + 0x534) as u32);
    let _ = call1(W134_FN_8006CDE0, this as u32);
    let _ = call1(W134_FN_800955F0, this as u32);

    let gate = call4_f64(
        W134_FN_80027B00,
        read_f32(crate::platform::rel(W134_DAT_80B2C728)) as f64,
        this as u32,
        0,
        0,
    );
    // observed: `rlwinm r0,r3,0,31,31` + `bne` is the bit-0 test.
    if (gate & 1) == 0 {
        let mut pos = crate::platform::GuestLocal::new( [
            crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
            crate::game::layouts::DBaseActor::at(this as usize).pos().y() + read_f32(crate::platform::rel(W134_DAT_80B2C72C)),
            crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
        ]);
        let emit =
            DaEnCoinJugemUnk8d0::at(DaEnCoinJugem::at(this).unk_8d0() as usize).unk_a0() as usize;
        let _ = call6(
            emit,
            (this + DaEnCoinJugem::OFFSET_UNK_8D0) as u32,
            crate::platform::rel(W134_STR_WM_OB_COIN),
            0,
            pos.as_mut_ptr() as u32,
            0,
            0,
        );
    }

    let _ = call1(W134_FN_80027A60, this as u32);
    let _ = call1(W134_FN_80036A70, this as u32);
    let _ = call1(W134_FN_80027D70, this as u32);
    let _ = call1(W134_FN_8007FDA0, (this + 0x534) as u32);
}


/// Registers the two `daEnCoinJugem_c` states.
///
/// Visible names are `JugemHo...` and `Jugemth...`, both truncated. Both share
/// state vtable `0x80B40D88` and callback [`CB_COIN_JUGEM`].
///
/// # Original
/// - Ghidra: `FUN_80a444f0` at `0x80A444F0` (448 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a444f0_FUN_80a444f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates two `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data; both parameter blocks must be readable.
///
/// # Confidence
/// high - two explicit registrations; both names are truncated.
pub unsafe fn register_coin_jugem_states() {
    register_state(
        crate::platform::rel(0x80B7_0BD8),
        crate::platform::rel(0x80B7_0BE8),
        crate::platform::rel(0x80B4_0D40),
        crate::platform::rel(0x80B4_0D88),
        crate::platform::rel(0x80B4_0CF8),
        crate::platform::rel(CB_COIN_JUGEM),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_0C18),
        crate::platform::rel(0x80B7_0C28),
        crate::platform::rel(0x80B4_0D64),
        crate::platform::rel(0x80B4_0D88),
        crate::platform::rel(0x80B4_0D1C),
        crate::platform::rel(CB_COIN_JUGEM),
        None,
    );
}

/// Allocates and constructs a `0xA00`-byte coin-family actor.
///
/// The chain is the same as [`class_init_80a432d0`] up to the `+0x8A8` sub-object,
/// then installs class vtable `0x80B40708` and the special model block at
/// `+0x8D0` (`0x802D7AA0`, vtable `0x80329958`). The tail fields
/// `+0x9E4..+0x9F4` are zeroed, including two bytes at `+0x9EC/+0x9ED`.
///
/// # Original
/// - Ghidra: `FUN_80a43f40` at `0x80A43F40` (308 bytes)
/// - Symbol: `daEnCoinJugem_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a43f40_FUN_80a43f40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Allocates heap memory and runs the class base constructor.
///
/// # Safety
/// Same requirements as [`alloc_crasher_actor`].
///
/// # Confidence
/// medium - vtable `0x80B40708` sits immediately after the
/// `daEnCoinFloor_c` state vtable `0x80B406BC`, so this is most likely that
/// class, but the profile registry is the final authority; the name stays
/// address-based.
pub unsafe fn class_init_80a43f40() -> usize {
    let base = call1(FN_801628C0, 0xA00) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + DBase::OFFSET_VPTR, 0x8030_1EA8);
        call1(FN_8007F7A0, (base + 0x534) as u32);
        platform::write_u32(base + DBase::OFFSET_VPTR, crate::platform::rel(0x80B3_A828));
        call1(FN_800145B0, (base + 0x698) as u32);
        platform::write_u32(base + DBase::OFFSET_VPTR, 0x8030_2D78);
        call1(FN_80069020, (base + 0x74C) as u32);
        DaEnCoinJugemBase::at(base).set_unk_768(0);
        call1(FN_80169CD0, (base + 0x76C) as u32);
        call1(FN_80169CD0, (base + 0x7AC) as u32);
        call1(FN_80169CD0, (base + 0x7EC) as u32);
        call1(FN_80168D10, (base + DaEnCoinJugemBase::OFFSET_UNK_82C) as u32);
        DaEnCoinJugemBase::at(base).set_unk_82c(crate::platform::rel(0x80B3_30E0));
        call1(FN_80168D10, (base + DaEnCoinJugemBase::OFFSET_UNK_864) as u32);
        DaEnCoinJugemBase::at(base).set_unk_864(crate::platform::rel(0x80B3_30E0));
        DaEnCoinJugemBase::at(base).set_unk_89c(0x8032_95D8);
        DaEnCoinJugemBase::at(base).set_unk_8a0(0);
        DaEnCoinJugemBase::at(base).set_unk_8a4(0);
        call1(FN_8016A5E0, (base + 0x8A8) as u32);
        DaEnCoinJugemBase::at(base).set_unk_89c(0x8032_9578);
        DaEnCoinJugemBase::at(base).set_unk_8c4(0);
        platform::write_u32(base + DBase::OFFSET_VPTR, crate::platform::rel(0x80B4_0708));
        call1(FN_802D7AA0, (base + DaEnCoinJugemBase::OFFSET_UNK_8D0) as u32);
        DaEnCoinJugemBase::at(base).set_unk_8d0(0x8032_9958);
        DaEnCoinJugemBase::at(base).set_unk_9e4(0);
        DaEnCoinJugemBase::at(base).set_unk_9e8(0);
        DaEnCoinJugemBase::at(base).set_unk_9ec(0);
        DaEnCoinJugemBase::at(base).set_unk_9ed(0);
        DaEnCoinJugemBase::at(base).set_unk_9f0(0);
        DaEnCoinJugemBase::at(base).set_unk_9f4(0);
    }
    base
}

/// Argument-swapping forwarder at `0x80A447D0`.
///
/// # Original
/// - Ghidra: `FUN_80a447d0` at `0x80A447D0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a447d0_FUN_80a447d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - the `(second, second, first)` reshuffle is literal; neither the
/// target's role nor the meaning of the two words is established.
pub unsafe fn call_interface_slot_18_80a447d0(first: u32, second: u32) {
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second copy of the argument-swapping forwarder at `0x80A447D0`.
///
/// # Original
/// - Ghidra: `FUN_80a44800` at `0x80A44800` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a44800_FUN_80a44800.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - same literal reshuffle as [`call_interface_slot_18_80a447d0`]; the two functions differ
/// only in address.
pub unsafe fn call_interface_slot_24_80a44800(first: u32, second: u32) {
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Copies the position and the `+0x102` angle of the actor behind the `+0x9F8`
/// link.
///
/// # Original
/// - Ghidra: `FUN_80a441e0` at `0x80A441E0` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a441e0_FUN_80a441e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x9FC` is the copy gate, `+0x9F8` the class-list id,
///   `+0xAC..+0xB4` the destination position and `+0x102` the angle.
///
/// # Side effects
/// Writes `+0xAC`, `+0xB0` (twice), `+0xB4` and `+0x102` when the gate is set and
/// the lookup succeeds.
///
/// # Safety
/// The lookup target, the found object and the actor must be live.
///
/// # Confidence
/// medium - every field is literal, but the `y` bias lives in `main.dol` at
/// `0x8042B354` and is read at run time because that word is not in this
/// checkout.
pub unsafe fn copy_jugem_source_pose_80a441e0(this: usize) {
    if DaEnCoinJugem::at(this).unk_9fc() == 0 {
        return;
    }
    let source = call1(W136_FN_80162D00, DaEnCoinJugem::at(this).unk_9f8()) as usize;
    if source == 0 {
        return;
    }

    DBaseActor::at(this).pos().set_x(DaEnCoinJugemSource::at(source).unk_7f8());
    let bias = read_f32(W136_DAT_8042B354);
    let y = DaEnCoinJugemSource::at(source).unk_7fc();
    DBaseActor::at(this).pos().set_y(y);
    ActUnk80a441e0::at(this).set_unk_b4(DaEnCoinJugemSource::at(source).unk_800());
    // observed: `+0xB0` is written twice in the shipped stream; the biased
    // value wins and the first store is kept for parity.
    DBaseActor::at(this).pos().set_y(y - bias);
    ActUnk80a441e0::at(this).set_unk_102(DaEnCoinJugemSource::at(source).unk_102());
}

/// Deleting destructor of the CoinJugem class vtable.
///
/// # Original
/// - Ghidra: `FUN_80a446b0` at `0x80A446B0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a446b0_FUN_80a446b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: slot 0 of the vtable at `0x80B40D90`; `0` is a no-op.
/// - `free_count`: signed; only a positive value frees the actor.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// `0x8015F800(this, 0)` and, for `free_count > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live CoinJugem actor.
///
/// # Confidence
/// high - word-for-word the same 22 instructions as [`destroy_state_id_80a43dc0`]; only the
/// two branch displacements and the two `bl` displacements differ.
pub unsafe fn destroy_state_id_80a446b0(this: usize, free_count: i32) -> usize {
    if this != 0 {
        call2(W138_FN_8015F800, this as u32, 0);
        if free_count > 0 {
            call1(W138_FN_802B9280, this as u32);
        }
    }
    this
}

/// Emits the `0x192` position lookup on a point.
///
/// The caller (`lakitu_body_throw_state_machine_80a94eb0`) treats the returned handle as a player pointer
/// and writes `player + 0x9F8` / `+0x9FC`.
///
/// # Original
/// - Ghidra: `FUN_80a443a0` at `0x80A443A0` (24 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a443a0_FUN_80a443a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `point`: the position record, moved to `r5` before `r3` becomes the kind.
///
/// # Returns
/// The factory's handle (`0` when no player matches).
///
/// # Side effects
/// Tail-branches to `0x80064610(0x192, 0, point, 0, 0)`.
///
/// # Safety
/// `point` must address a live record.
///
/// # Confidence
/// high - the move, the kind and the three zero arguments are literal; the op
/// id's role is named from the caller, not from the factory.
pub unsafe fn forward_to_d_actor_construct_80a443a0(point: usize) -> u32 {
    call5(W140_FN_80064610, 0x192, 0, point as u32, 0, 0)
}
