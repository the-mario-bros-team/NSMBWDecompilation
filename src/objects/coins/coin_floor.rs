//! `daEnCoinFloor_c`: 12 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80a432d0Other};
use crate::game::layouts::{ActUnk80a435c0};
use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DaEnCoinFloor};
use crate::game::layouts::{DaEnCoinFloorBase, DaEnCoinFloorFound, DaEnCoinFloorOther, DaEnCoinFloorSub};


/// Finds a target, validates it and switches to the tracked state.
///
/// `0x80A43660(actor)` searches class `0x261` for a matching marker byte at
/// `+0x912`. If found, `0x80A436C0(actor, target)` decides whether the target
/// is usable: a zero result calls `0x80162510(actor)` (retire), otherwise the
/// model is updated with `0x80A43810`, [`place_floor_coin_model_80a43910`] runs and the class
/// state switches through `+0xD4` to `0x80B70BA8`.
///
/// # Original
/// - Ghidra: `FUN_80a439a0` at `0x80A439A0` (128 bytes)
/// - Symbol: `daEnCoinFloor_c::executeState_FloorSearch()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a439a0_FUN_80a439a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - coin actor; the marker byte lives at `+0x912`.
///
/// # Side effects
/// Updates the model and may retire the actor or switch state.
///
/// # Safety
/// The search/match callees and the actor vtable must be valid.
///
/// # Confidence
/// medium - Ghidra prints no argument for `0x80A43660`; the actor is inferred
/// from the live register, while the rest of the flow is explicit.
pub unsafe fn execute_state_floor_search(actor: usize) {
    // inferred: Ghidra prints no argument for the class-0x261 search.
    let target = call1(crate::platform::rel(0x80A4_3660), actor as u32);
    if target == 0 {
        return;
    }

    let usable = call2(crate::platform::rel(0x80A4_36C0), actor as u32, target);
    if usable == 0 {
        call1(0x8016_2510, actor as u32);
    } else {
        call1(crate::platform::rel(0x80A4_3810), actor as u32);
        crate::platform::in_frame(crate::platform::rel(0x80A4_3910u32), || place_floor_coin_model_80a43910(actor));
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + crate::game::vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            actor as u32,
            crate::platform::rel(0x80B7_0BA8),
        );
    }
}

/// Per-frame model/ground update for the coin actor.
///
/// `0x8007F950`/`0x8007FDA0` bracket the model update at `+0x534`,
/// `0x80A43810` recomputes the `+0x8D0` transform, and `0x80036A70` asks the
/// scene whether the coin is over a valid cell. When it is, `0x800777B0`
/// submits the quantised grid coordinates; [`place_floor_coin_model_80a43910`] commits the model
/// position last.
///
/// # Original
/// - Ghidra: `FUN_80a43a40` at `0x80A43A40` (148 bytes)
/// - Symbol: `daEnCoinFloor_c::executeState_AngleMove()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a43a40_FUN_80a43a40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - coin actor with model block `+0x534` and grid position `+0x908`.
///
/// # Side effects
/// Runs the model begin/end pair and writes the model transform.
///
/// # Safety
/// The model block and the scene grid object at `0x80429DD0` must be valid.
///
/// # Confidence
/// high - the begin/end pair, the grid query and the quantisation masks are
/// explicit.
pub unsafe fn execute_state_angle_move(actor: usize) {
    call1(0x8007_F950, (actor + 0x534) as u32);
    call1(crate::platform::rel(0x80A4_3810), actor as u32);

    if call1(0x8003_6A70, actor as u32) != 0 {
        call4(
            0x8007_77B0,
            platform::read_u32(0x8042_9DD0),
            ((DaEnCoinFloor::at(actor).unk_908() as i32) & 0xFFFF) as u32,
            (((-DaEnCoinFloor::at(actor).unk_90c()) as i32) & 0xFFFF) as u32,
            crate::game::layouts::DActor::at(actor as usize).layer() as u32,
        );
    }

    call1(0x8007_FDA0, (actor + 0x534) as u32);
    crate::platform::in_frame(crate::platform::rel(0x80A4_3910u32), || place_floor_coin_model_80a43910(actor));
}


/// Registers the two `daEnCoinFloor_c` states.
///
/// Visible names are `FloorSe...` and `AngleMo...`, both truncated by the
/// export's 16-character symbol limit. Both share state vtable `0x80B406BC`
/// and callback [`CB_COIN_FLOOR`].
///
/// # Original
/// - Ghidra: `FUN_80a43c00` at `0x80A43C00` (448 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a43c00_FUN_80a43c00.c`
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
pub unsafe fn register_coin_floor_states() {
    register_state(
        crate::platform::rel(0x80B7_0B58),
        crate::platform::rel(0x80B7_0B68),
        crate::platform::rel(0x80B4_0670),
        crate::platform::rel(0x80B4_06BC),
        crate::platform::rel(0x80B4_0628),
        crate::platform::rel(CB_COIN_FLOOR),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_0B98),
        crate::platform::rel(0x80B7_0BA8),
        crate::platform::rel(0x80B4_0698),
        crate::platform::rel(0x80B4_06BC),
        crate::platform::rel(0x80B4_064C),
        crate::platform::rel(CB_COIN_FLOOR),
        None,
    );
}

/// Allocates and constructs a `0x918`-byte coin-family actor.
///
/// The constructor chain installs temporary vtables `0x80301EA8`,
/// `0x80B3A828` and `0x80302D78`, initialises the model block at `+0x74C`,
/// three holders at `+0x76C/+0x7AC/+0x7EC`, two colour holders at
/// `+0x82C/+0x864`, the sub-object at `+0x8A8`, and finishes with the class
/// vtable `0x80B40034` plus a model block at `+0x8D0`.
///
/// # Original
/// - Ghidra: `FUN_80a432d0` at `0x80A432D0` (276 bytes)
/// - Symbol: `daEnCoinFloor_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a432d0_FUN_80a432d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Allocates heap memory and runs the class base constructor.
///
/// # Safety
/// Same requirements as [`alloc_crasher_actor`]; `0x801628C0` must be the
/// allocator for the running heap.
///
/// # Confidence
/// medium - the construction flow is explicit, but the profile registry is the
/// authority for which coin class owns vtable `0x80B40034`; the name therefore
/// stays address-based.
pub unsafe fn class_init_80a432d0() -> usize {
    let base = call1(FN_801628C0, 0x918) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + DBase::OFFSET_VPTR, 0x8030_1EA8);
        call1(FN_8007F7A0, (base + 0x534) as u32);
        platform::write_u32(base + DBase::OFFSET_VPTR, crate::platform::rel(0x80B3_A828));
        call1(FN_800145B0, (base + 0x698) as u32);
        platform::write_u32(base + DBase::OFFSET_VPTR, 0x8030_2D78);
        call1(FN_80069020, (base + 0x74C) as u32);
        DaEnCoinFloorBase::at(base).set_unk_768(0);
        call1(FN_80169CD0, (base + 0x76C) as u32);
        call1(FN_80169CD0, (base + 0x7AC) as u32);
        call1(FN_80169CD0, (base + 0x7EC) as u32);
        call1(FN_80168D10, (base + DaEnCoinFloorBase::OFFSET_UNK_82C) as u32);
        DaEnCoinFloorBase::at(base).set_unk_82c(crate::platform::rel(0x80B3_30E0));
        call1(FN_80168D10, (base + DaEnCoinFloorBase::OFFSET_UNK_864) as u32);
        DaEnCoinFloorBase::at(base).set_unk_864(crate::platform::rel(0x80B3_30E0));
        DaEnCoinFloorBase::at(base).set_unk_89c(0x8032_95D8);
        DaEnCoinFloorBase::at(base).set_unk_8a0(0);
        DaEnCoinFloorBase::at(base).set_unk_8a4(0);
        call1(FN_8016A5E0, (base + 0x8A8) as u32);
        DaEnCoinFloorBase::at(base).set_unk_89c(0x8032_9578);
        DaEnCoinFloorBase::at(base).set_unk_8c4(0);
        platform::write_u32(base + DBase::OFFSET_VPTR, crate::platform::rel(0x80B4_0034));
        call1(FN_800145B0, (base + 0x8D0) as u32);
        DaEnCoinFloorBase::at(base).set_unk_8f4(0);
        DaEnCoinFloorBase::at(base).set_unk_8f8(0);
    }
    base // r3: the new actor, or 0 (`mr r3,r29`)
}

/// Writes the coin model position and facing into the `+0x8D0` block.
///
/// The model block receives `x - 0x80B2C70C`, `-(z + 0x80B2C70C)` and `y`
/// through `0x800146B0`, then the yaw `-*(i16 *)(+0x104)` through
/// `0x800146F0`. This is the same pair used by [`place_coin_model_80a426f0`] for the
/// `+0x698` block.
///
/// # Original
/// - Ghidra: `FUN_80a43910` at `0x80A43910` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a43910_FUN_80a43910.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - coin actor with model block `+0x8D0`.
///
/// # Side effects
/// Writes the model transform.
///
/// # Safety
/// The block at `+0x8D0` must be an initialised model transform.
///
/// # Confidence
/// high - both calls and every arithmetic term are explicit.
pub unsafe fn place_floor_coin_model_80a43910(actor: usize) {
    call4_f64x3(
        0x8001_46B0,
        (DBaseActor::at(actor).pos().x() - read_f32(crate::platform::rel(0x80B2_C70C))) as f64,
        -(read_f32(crate::platform::rel(0x80B2_C70C)) + DBaseActor::at(actor).pos().y()) as f64,
        DBaseActor::at(actor).pos().z() as f64,
        (actor + 0x8D0) as u32,
    );
    let yaw = -(DBaseActor::at(actor).angle().z()) as i32;
    call3_f64(
        0x8001_46F0,
        DBaseActor::at(actor).scale().x() as f64,
        (actor + 0x8D0) as u32,
        yaw as u32,
    );
}

/// Ticks the `+0x394` holder and reports success.
///
/// The export prints no argument for the `+0x10` slot, which is a plain
/// "release the holder" call on the object stored at `+0x394`.
///
/// # Original
/// - Ghidra: `FUN_80a435c0` at `0x80A435C0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a435c0_FUN_80a435c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: the object owning the `+0x394` holder.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Runs the holder's `+0x10` virtual slot.
///
/// # Safety
/// The holder and its vtable must be live.
///
/// # Confidence
/// medium - the slot and the constant return are literal; the slot's argument
/// is implicit in the live `r3`.
pub unsafe fn call_member_394_slot_10_80a435c0(object: usize) -> u32 {
    // `lwzu r12,0x394(r3)`: the holder is embedded at `+0x394` (vtable at its
    // first word) and is the receiver.
    let holder = object + 0x394;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x10) as usize, holder as u32);
    1
}

/// Finds the class-`0x261` object whose `+0x4F4` byte matches `+0x912`.
///
/// `0x80162D50(0x261, index)` walks the registered objects. The first entry
/// whose `+0x4F4` byte equals this actor's `+0x912` is returned; an exhausted
/// list returns zero.
///
/// # Original
/// - Ghidra: `FUN_80a43660` at `0x80A43660` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a43660_FUN_80a43660.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the actor whose `+0x912` selector byte is matched.
///
/// # Returns
/// The matching object, or zero.
///
/// # Side effects
/// Only the registry walk; no writes.
///
/// # Safety
/// The actor must be readable and every registry entry must be a full object.
///
/// # Confidence
/// high - the loop, the byte compare and the two exits are literal.
pub unsafe fn find_matching_actor_80a43660(actor: usize) -> usize {
    let mut index = 0u32;
    loop {
        let found = call2(FN_80162D50, 0x261, index);
        if found == 0 {
            return 0;
        }
        if DaEnCoinFloor::at(actor).unk_912() == DaEnCoinFloorFound::at(found as usize).unk_4f4() {
            return found as usize;
        }
        index = found;
    }
}

// --- The twelve specification bodies ----------------------------------------

/// Deleting destructor of the `Wm_ob_coin` CoinFloor class vtable.
///
/// # Original
/// - Ghidra: `FUN_80a43dc0` at `0x80A43DC0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a43dc0_FUN_80a43dc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: slot 0 of the vtable at `0x80B406C4`; `0` is a no-op.
/// - `free_count`: signed; only a positive value frees the actor.
///
/// # Returns
/// `this`, unchanged - the epilogue copies `r30` back into `r3` on both paths.
///
/// # Side effects
/// Releases the state object with `0x8015F800(this, 0)`; for `free_count > 0`
/// it also frees the block with `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live CoinFloor actor.
///
/// # Confidence
/// high - the guard, the two calls, the `bgt` and the saved-register return are
/// literal; the 22 words match the ledgered `destruct_and_free_when_flagged_80a1f390` once the branch
/// displacements are normalised.
pub unsafe fn destroy_state_id_80a43dc0(this: usize, free_count: i32) -> usize {
    if this != 0 {
        call2(W138_FN_8015F800, this as u32, 0);
        if free_count > 0 {
            call1(W138_FN_802B9280, this as u32);
        }
    }
    this
}

/// Rotates a 3-vector into screen space and clips it.
///
/// The angle is `0x4000 - +0x910` (a mirror about the +90Ã‚° axis); the radius is
/// `8.0 + +0x8FC + other+0x4D4`. The rotated point
/// `(other+0x4B8 + radius*cos, other+0x4BC + radius*sin)` lands in
/// `+0x908`/`+0x90C` and is passed to the clip test as
/// `((int)x & 0xFFFF, (int)-y & 0xFFFF)`.
///
/// # Original
/// - Ghidra: `FUN_80a436c0` at `0x80A436C0` (328 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a436c0_FUN_80a436c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the effect record; `+0x900` receives `*other`, `+0x904` the radius,
///   `+0x908`/`+0x90C` the rotated x/y and `+0x910` the source angle.
/// - `other`: the owner; `+0x4B8`/`+0x4BC`/`+0x4C0` is its anchor and `+0x4D4`
///   its radius bias.
///
/// # Returns
/// `1` when the clip test missed, `0` when it hit (the polarity is inverted).
///
/// # Side effects
/// Writes the four record words and, on a hit, sets bit 0 of the BSS byte
/// `0x80429D14`.
///
/// # Safety
/// Both records must be live and the clip manager must exist.
///
/// # Confidence
/// high - both `subfic`/`extsh` conversions, the two `psq_l` angle loads, the
/// `fneg` of the y term and the inverted return are literal.
pub unsafe fn check_coin_anchor_tile_80a436c0(this: usize, other: usize) -> u32 {
    // observed: `subfic r0,r0,0x4000` then `extsh`.
    let angle = 0x4000u16.wrapping_sub(DaEnCoinFloor::at(this).unk_910() as u16);
    DaEnCoinFloor::at(this).set_unk_900(ActUnk80a432d0Other::at(other).unk_0());
    // observed: `fadds f1,+0x8FC,other+0x4D4` first, then `8.0 +`.
    let radius = 8.0 + (DaEnCoinFloor::at(this).unk_8fc() + DaEnCoinFloorOther::at(other).unk_4d4());
    DaEnCoinFloor::at(this).set_unk_904(radius);

    let cos = w141_cos16(angle as f32 * (1.0 / 256.0));
    let sin = w141_sin16(angle as f32 * (1.0 / 256.0));
    let x = DaEnCoinFloorOther::at(other).unk_4b8() + radius * cos;
    let y = DaEnCoinFloorOther::at(other).unk_4bc() + radius * sin;
    DaEnCoinFloor::at(this).set_unk_908(x);
    DaEnCoinFloor::at(this).set_unk_90c(y);

    let manager = platform::read_u32(W141_PTR_80429DD0);
    let layer = platform::read_u8(W141_DAT_80429D28) as u32;
    let hit = call4(
        W141_FN_80077810,
        manager,
        (x as i32 as u32) & 0xFFFF,
        (-y as i32 as u32) & 0xFFFF,
        layer,
    );
    if hit != 0 {
        platform::write_u8(
            platform::read_u32(W141_DAT_80429D14) as usize,
            platform::read_u8(platform::read_u32(W141_DAT_80429D14) as usize) | 1,
        );
        return 0;
    }
    1
}

// --- 125d. `0x80A43810` follow a sub-actor at a fixed radius -----------------

/// Places the actor behind a sub-actor at the `+0x904` radius.
///
/// The sub-actor id `+0x900` is resolved; a miss runs `0x80064D10(this, 0)`
/// (the detach/hide path) and returns. Otherwise the angle is the sub-actor's
/// heading plus a quarter turn minus `+0x910`, the position is the sub-actor's
/// `+0x4B8/+0x4BC` anchor plus the radius times `(cos, sin)`, z is copied, and
/// the actor's own heading becomes that angle minus the same quarter turn.
///
/// # Original
/// - Ghidra: `FUN_80a43810` at `0x80A43810` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a43810_FUN_80a43810.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the follower; `+0x900` the sub-actor id, `+0x904` the radius,
///   `+0x910` the heading offset.
///
/// # Side effects
/// Writes the position and `+0x104`; on a missed id it calls `0x80064D10`.
///
/// # Safety
/// A resolved sub-actor must stay live for the duration of the call.
///
/// # Confidence
/// high - the id test, the `+0x4000` arithmetic and both trig calls are literal
/// in the export; the z copy is a raw 32-bit store.
pub unsafe fn place_coin_around_actor_80a43810(this: usize) {
    let sub = call1(W141_FN_80162D00, DaEnCoinFloor::at(this).unk_900()) as usize;
    if sub == 0 {
        let _ = call2(W140_FN_80064D10, this as u32, 0);
        return;
    }

    let angle16 = DaEnCoinFloorSub::at(sub).unk_104()
        .wrapping_add(0x4000)
        .wrapping_sub(DaEnCoinFloor::at(this).unk_910());
    let angle = (angle16 as u16) as f32 * read_f32(crate::platform::rel(W143_F32_80B2C718));

    let point = DaEnCoinFloorSub::at(sub);
    let (x, y, z) = (point.unk_4b8(), point.unk_4bc(), point.unk_4c0());
    let cosine = w141_cos16(angle);
    let next_x = x + DaEnCoinFloor::at(this).unk_904() * cosine;
    let sine = w141_sin16(angle);
    let next_y = y + DaEnCoinFloor::at(this).unk_904() * sine;
    DBaseActor::at(this).pos().set_x(next_x);
    ActUnk80a435c0::at(this).set_unk_b4(z);
    ActUnk80a435c0::at(this).set_unk_b0(next_y);
    DBaseActor::at(this).angle().set_z((angle16.wrapping_sub(0x4000) as u16) as i16);
}

// --- 137e.4 `0x80A43EE0` `Wm_ob_coin` destructor thunk, `+0x18` ------------

/// World-map coin object this-adjust destructor, descriptor at `object + 0x18`.
///
/// Installed by `0x80B406E8`, slot `+0x18` of the table at `0x80B406D0`. The
/// class string `"Wm_ob_coin"` lives at `0x80B406FC`.
///
/// # Original
/// - Ghidra: `FUN_80a43ee0` at `0x80A43EE0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a43ee0_FUN_80a43ee0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: coin object whose `+0x18` sub-object owns the descriptor.
/// - `param_2`: receiver.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// `param_1 + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// medium - the offset and the vtable slot are literal and `interface_call`
/// models the hidden `r12` operand.
pub unsafe fn call_interface_slot_18_80a43ee0(param_1: u32, param_2: u32) {
    // observed: `addi r12,r5,0x18` at 0x80A43EF4.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

// --- 137e.5 `0x80A43F10` `Wm_ob_coin` destructor thunk, `+0x24` ------------

/// World-map coin object this-adjust destructor, descriptor at `object + 0x24`.
///
/// Installed by `0x80B406EC`, slot `+0x1C` of the table at `0x80B406D0`.
///
/// # Original
/// - Ghidra: `FUN_80a43f10` at `0x80A43F10` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a43f10_FUN_80a43f10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: coin object whose `+0x24` sub-object owns the descriptor.
/// - `param_2`: receiver.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// `param_1 + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// medium - the offset and the vtable slot are literal and `interface_call`
/// models the hidden `r12` operand.
pub unsafe fn call_interface_slot_24_80a43f10(param_1: u32, param_2: u32) {
    // observed: `addi r12,r5,0x24` at 0x80A43F24.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
