//! `daEnCoinJump_c`: 8 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80a44830Owner};
use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActorMultiState, DEn};
use crate::game::layouts::{DaEnCoinJump, DaEnCoinMain};


/// State entry: decodes the `+0x8DC` mode word into three tables, probes the
/// current position and either arms the hit path or clears the flag.
///
/// # Original
/// - Ghidra: `FUN_80a44ba0` at `0x80A44BA0` (236 bytes)
/// - Symbol: `daEnCoinJump_c::initializeState_Jump()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a44ba0_FUN_80a44ba0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - Actor; mode at `+0x8DC`, table index at `+0x8E0`, position at
///   `+0xAC`/`+0xB0`/`+0xB4`, heading flag byte at `+0x38F`.
///
/// # Side effects
/// Writes `+0xEC` from the 3.5/3.75/4.0/3.0 table at `0x80B2C768`, `+0xE8`
/// from the 0.5/-0.5/1.0/-1.0 table at `0x80B2C748`, `+0xF0` from the 0.0
/// word at `0x80B2C734` and `+0x8D0` from the Ã‚±0.3 table at `0x80B2C778`.
/// Calls `0x80027510`, then the four-argument ground query `0x80075270`.
/// Query results `1` or `2` set `+0x45D`, copy `+0x114`/`+0xF8` to
/// `+0x4F0`/`+0x4F4` and call `0x80027710`; any other result clears
/// `+0x45D`. Finally clears `+0x74A` and calls `0x80027A70`.
///
/// # Safety
/// `this` must be a live instance; the query output block is a local
/// four-word buffer.
///
/// # Confidence
/// medium - every table offset and store is literal, but which physical
/// quantity `+0xE8`/`+0xEC`/`+0x8D0` feed is inferred from the table shapes.
pub unsafe fn initialize_state_jump_80a44ba0(this: usize) {
    let mode = DaEnCoinJump::at(this).unk_8dc();
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(EN59_TBL_80B2C768) + ((mode >> 1) & 0xC) as usize)));
    let index = ((mode & 6) as i32 + DaEnCoinJump::at(this).unk_8e0()) as usize;
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(EN59_TBL_80B2C748) + index * 4)));
    let speed = platform::read_u32(
        crate::platform::rel(EN59_TBL_80B2C778) + DaEnCoinJump::at(this).unk_8e0() as usize * 4,
    );
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(EN59_DAT_80B2C734))));
    DaEnCoinJump::at(this).set_unk_8d0(f32::from_bits(speed));
    call2(EN59_FN_80027510, this as u32, 0);

    let mut probe = crate::platform::GuestLocal::new( [0u32; 4]);
    probe[0] = platform::read_u32(crate::platform::rel(EN59_DAT_80B2C734));
    let status = call4_f64x2(
        EN59_FN_80075270,
        crate::game::layouts::DBaseActor::at(this as usize).pos().x() as f64,
        crate::game::layouts::DBaseActor::at(this as usize).pos().y() as f64,
        crate::game::layouts::DActor::at(this as usize).layer() as u32,
        probe.as_mut_ptr() as u32,
    );
    if status.wrapping_sub(1) < 2 {
        DEn::at(this).set_in_water(true);
        DEn::at(this).set_saved_gravity(crate::game::layouts::DBaseActor::at(this as usize).gravity());
        DEn::at(this).set_saved_speed_target_y(crate::game::layouts::DBaseActor::at(this as usize).speed_target().y());
        call1(EN59_FN_80027710, this as u32);
    } else {
        DEn::at(this).set_in_water(false);
    }
    DaEnCoinMain::at(this).set_unk_74a(0);
    call1(EN59_FN_80027A70, this as u32);
}

/// Main per-frame update: steps the holder, the sweep and the ground checks,
/// reflects the `+0x8D0` speed when both contact bits are set, and commits.
///
/// # Original
/// - Ghidra: `FUN_80a44ca0` at `0x80A44CA0` (184 bytes)
/// - Symbol: `daEnCoinJump_c::executeState_Jump()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a44ca0_FUN_80a44ca0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - Actor; sweep speed at `+0x8D0`, holder at `+0x534`.
///
/// # Side effects
/// Calls `0x8007F950`, `0x8006CDE0`, `0x800955F0` and `0x80027A70`; when the
/// last returns `0` it probes with `0x80027B00` and, if both bit `3` and
/// bit `2` are set in the result, negates `+0x8D0`. A non-zero `0x80065110`
/// then calls `0x80027D00`. The frame ends with `0x80027A60`, `0x800276B0`,
/// `0x80027D70` and the `0x8007FDA0` holder step.
///
/// # Safety
/// All callees must be valid for a live actor; `this` writable.
///
/// # Confidence
/// medium - the guards, the bit tests and every call are literal; the callee
/// roles and the physical meaning of `+0x8D0` are inferred.
pub unsafe fn execute_state_jump_80a44ca0(this: usize) {
    call1(EN59_FN_8007F950, (this + 0x534) as u32);
    call1(EN59_FN_8006CDE0, this as u32);
    call1(EN59_FN_800955F0, this as u32);
    if call1(EN59_FN_80027A70, this as u32) == 0 {
        let flags = call4_f64(
            EN59_FN_80027B00,
            DaEnCoinJump::at(this).unk_8d0() as f64,
            this as u32,
            1,
            0,
        );
        if (flags & 8) != 0 && (flags & 4) != 0 {
            DaEnCoinJump::at(this).set_unk_8d0(-DaEnCoinJump::at(this).unk_8d0());
        }
        if call1(EN59_FN_80065110, this as u32) != 0 {
            call1(EN59_FN_80027D00, this as u32);
        }
    }
    call1(EN59_FN_80027A60, this as u32);
    call1(EN59_FN_800276B0, this as u32);
    call1(EN59_FN_80027D70, this as u32);
    call1(EN59_FN_8007FDA0, (this + 0x534) as u32);
}


/// Allocating constructor of the `0x8E8`-byte actor in this block.
///
/// The constructor follows the module-wide skeleton: register, allocate, run
/// the base constructor, then initialise the holder at `+0x534`, the matrix
/// block at `+0x698`, the model block at `+0x74C`, two animation banks
/// (`+0x76C`/`+0x7AC`/`+0x7EC` and `+0x8F0`/`+0x930`/`+0x970`), two object
/// pools at `+0x82C`/`+0x864` and the `0x803295xx` pair at `+0x89C`.
///
/// # Original
/// - Ghidra: `FUN_80a44830` at `0x80A44830` (260 bytes)
/// - Symbol: `daEnCoinJump_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a44830_FUN_80a44830.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD74` entry call and the `0x802DCDC0` exit
///   call; they are the `_savegpr_27`/`_restgpr_27` pair and never register
///   anything.
///
/// # Returns
/// The new actor, or `0` when the allocation failed.
///
/// # Side effects
/// Allocates and initialises `0x8E8` bytes, writes the temporary vtables
/// `0x80301EA8`/`0x80B3A828`/`0x80302D78` while the sub-objects are built and
/// then the class vtable `0x80B40DCC`.
///
/// # Safety
/// Must run on a PowerPC target (or ABI-compatible host) with the REL loaded.
///
/// # Confidence
/// high - allocation size, all vtable stores and every sub-object offset are
/// literal.
pub unsafe fn class_init_80a44830() -> usize {
    let actor = call1(EN59_FN_801628C0, 0x8E8) as usize;
    if actor != 0 {
        call1(EN59_FN_80094E80, actor as u32);
        platform::write_u32(actor + DBase::OFFSET_VPTR, EN59_VT_80301EA8);
        call1(EN59_FN_8007F7A0, (actor + 0x534) as u32);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(EN59_VT_80B3A828));
        call1(EN59_FN_800145B0, (actor + 0x698) as u32);
        platform::write_u32(actor + DBase::OFFSET_VPTR, EN59_VT_80302D78);
        call1(EN59_FN_80069020, (actor + 0x74C) as u32);
        DaEnCoinJump::at(actor).set_unk_768(0);
        call1(EN59_FN_80169CD0, (actor + 0x76C) as u32);
        call1(EN59_FN_80169CD0, (actor + 0x7AC) as u32);
        call1(EN59_FN_80169CD0, (actor + 0x7EC) as u32);
        call1(EN59_FN_80168D10, (actor + DaEnCoinJump::OFFSET_UNK_82C) as u32);
        DaEnCoinJump::at(actor).set_unk_82c(crate::platform::rel(EN59_VT_80B330E0));
        call1(EN59_FN_80168D10, (actor + DaEnCoinJump::OFFSET_UNK_864) as u32);
        DaEnCoinJump::at(actor).set_unk_864(crate::platform::rel(EN59_VT_80B330E0));
        DaEnCoinJump::at(actor).set_unk_89c(EN59_VT_803295D8);
        DaEnCoinJump::at(actor).set_unk_8a0(0);
        DaEnCoinJump::at(actor).set_unk_8a4(0);
        call1(EN59_FN_8016A5E0, (actor + 0x8A8) as u32);
        DaEnCoinJump::at(actor).set_unk_89c(EN59_VT_80329578);
        DaEnCoinJump::at(actor).set_unk_8c4(0);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(EN59_VT_80B40DCC));
    }
    actor
}

/// Per-frame step: counts the `+0x8D8` timer down, runs the owner virtual
/// slot `+0x10`, then clears the actor mode.
///
/// # Original
/// - Ghidra: `FUN_80a44a40` at `0x80A44A40` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a44a40_FUN_80a44a40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - Actor; timer at `+0x8D8`, owner at `+0x394`.
///
/// # Returns
/// `1`, the dispose-callback convention of this REL.
///
/// # Side effects
/// Decrements the timer without going below zero, calls the owner's virtual
/// `+0x10` method with the owner pointer and calls `0x80064F50(this, 0)`.
///
/// # Safety
/// The owner vtable at `+0x394` must be valid; `this` writable.
///
/// # Confidence
/// medium - the guard, the decrement and the two calls are literal; the owner
/// method's identity is not established, so the argument is inferred.
pub unsafe fn step_jump_coin_timer_80a44a40(this: usize) -> u32 {
    if DaEnCoinJump::at(this).unk_8d8() != 0 {
        DaEnCoinJump::at(this).set_unk_8d8(DaEnCoinJump::at(this).unk_8d8().wrapping_sub(1));
    }
    let owner = platform::read_u32(this + DActorMultiState::OFFSET_STATE_MGR) as usize;
    call1(
        ActUnk80a44830Owner::at(owner).unk_10() as usize,
        (this + DActorMultiState::OFFSET_STATE_MGR) as u32,
    );
    call2(EN59_FN_80064F50, this as u32, 0);
    1
}

/// Holder reset: steps the `+0x534` holder and reports success.
///
/// # Original
/// - Ghidra: `FUN_80a44ad0` at `0x80A44AD0` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a44ad0_FUN_80a44ad0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - Actor; holder at `+0x534`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// One call to `0x8007F950` on the holder.
///
/// # Safety
/// The holder must be initialised.
///
/// # Confidence
/// high - the single call and its offset are literal.
pub unsafe fn forward_to_d_bg_ctr_release_80a44ad0(this: usize) -> u32 {
    call1(EN59_FN_8007F950, (this + 0x534) as u32);
    1
}

/// Deleting destructor for the first `0xAE8`-byte actor in this block.
///
/// # Original
/// - Ghidra: `FUN_80a44f80` at `0x80A44F80` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a44f80_FUN_80a44f80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - Object to tear down; may be null.
/// - `free_flag` - positive values free the allocation.
///
/// # Returns
/// `this`, so a caller can chain the release.
///
/// # Side effects
/// Runs the base destructor `0x8015F800(this, 0)` and, for a positive flag,
/// `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live instance or null.
///
/// # Confidence
/// high - the null test, the base call and the `> 0` free test are literal.
pub unsafe fn destroy_state_id_80a44f80(this: usize, free_flag: i32) -> usize {
    if this != 0 {
        call2(EN59_FN_8015F800, this as u32, 0);
        if free_flag > 0 {
            call1(EN59_FN_802B9280, this as u32);
        }
    }
    this
}

/// Argument-swapping forwarder at `0x80A450A0`.
///
/// # Original
/// - Ghidra: `FUN_80a450a0` at `0x80A450A0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a450a0_FUN_80a450a0.c`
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
/// low - the reshuffle is literal; the target's role is unknown.
pub unsafe fn call_interface_slot_18_80a450a0(first: u32, second: u32) {
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second argument-swapping forwarder at `0x80A450D0`.
///
/// # Original
/// - Ghidra: `FUN_80a450d0` at `0x80A450D0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a450d0_FUN_80a450d0.c`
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
/// low - identical to [`call_interface_slot_18_80a450a0`]; only the address differs.
pub unsafe fn call_interface_slot_24_80a450d0(first: u32, second: u32) {
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
