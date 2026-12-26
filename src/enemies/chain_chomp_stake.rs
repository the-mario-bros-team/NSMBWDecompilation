//! `daEnWanPile_c`: 12 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DActor, DBaseActor, DaEnWanPile};

/// Module data at `0x80B3_274C`.
const F32_80B3274C: usize = 0x80B3_274C;
/// Module data at `0x80B7_94B8`.
const DESC_80B794B8: usize = 0x80B7_94B8;
/// Module data at `0x80B3_2728`.
const F32_80B32728: usize = 0x80B3_2728;
/// Module data at `0x80B3_272C`.
const F32_80B3272C: usize = 0x80B3_272C;
/// Module data at `0x80B3_2730`.
const F32_80B32730: usize = 0x80B3_2730;
/// Module data at `0x80B7_94F8`.
const DESC_80B794F8: usize = 0x80B7_94F8;
/// Module data at `0x80B6_BC58`.
const VTABLE_80B6BC58: usize = 0x80B6_BC58;
/// Module data at `0x8037_7C48`.
const DATA_80377C48: usize = 0x8037_7C48;
/// Module data at `0x8042_A038`.
const DATA_8042A038: usize = 0x8042_A038;
/// Module data at `0x80B6_BC30`.
const STR_WANWAN: usize = 0x80B6_BC30;
/// Module data at `0x80B6_BC1C`.
const MODEL_WANWAN: usize = 0x80B6_BC1C;
/// Module data at `0x80B6_BC38`.
const JOINT_WANWAN_KUI: usize = 0x80B6_BC38;
/// Module data at `0x80B6_BC44`.
const JOINT_WANWAN_CHAIN: usize = 0x80B6_BC44;


/// Steps the actor down a per-countdown height ramp.
///
/// `0x8006CD40` runs first. The target height is
/// `+0x560 - 16.0 * (3 - +0x568)`; when the actor's `+0xB0` is already at or
/// below it, `+0xB0` is snapped to the target and either the spawn latch path
/// runs (`+0x568 < 1`, ending with `0x80064D10(actor, 1)`) or the
/// `0x80B794B8` state is entered.
///
/// The export spells the countdown conversion as
/// `CONCAT44(0x43300000, (3 - x) ^ 0x80000000) - DAT_80b32770`, which is the
/// usual unsigned-int-to-double idiom (`DAT_80b32770` holds the `2^52`
/// bias); the subtraction is therefore simply `3 - x`.
///
/// # Original
/// - Ghidra: `FUN_80b20550` at `0x80B20550` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b20550_FUN_80b20550.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0x678`-byte actor.
///
/// # Side effects
/// May write `actor + 0xB0`, spawn the effect, switch state or end the actor.
///
/// # Safety
/// `actor` must be live; `0x8006CD40` and the two helper calls must be
/// callable.
///
/// # Confidence
/// medium - the ramp arithmetic and both branches are literal; the role of
/// `0x8006CD40` is `// unknown:`.
pub unsafe fn da_en_wan_pile_execute_state_damage(actor: usize) {
    let wan_pile = DaEnWanPile::at(actor);
    call1(D_BASE_ACTOR_POS_MOVE, actor as u32);
    let countdown = (3 - (wan_pile.unk_568() as i32)) as f32;
    let target = wan_pile.unk_560() - read_f32(crate::platform::rel(F32_80B3274C)) * countdown;
    if crate::game::layouts::DBaseActor::at(actor as usize).pos().y() <= target {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(target);
        if (wan_pile.unk_568() as i32) < 1 {
            platform::in_frame(crate::platform::rel(0x80B2_0450u32), || chain_chomp_stake_call_80b1d9b0_on_linked_actor_once_80b20450(actor));
            platform::in_frame(crate::platform::rel(0x80B2_04A0u32), || chain_chomp_stake_spawn_chain_effect_80b204a0(actor));
            call2(D_ACTOR_DELETE_ACTOR, actor as u32, 1);
        } else {
            switch_state(actor, crate::platform::rel(DESC_80B794B8));
        }
    }
}


/// Writes the `+0x544` and `+0x550` animation-holder matrices from the actor
/// position and its `+0x55C` offset block.
///
/// Each half builds a three-float position, passes it through the vector
/// pre-transform `0x80064AF0(vector, 0, 1)` (no angle triple), converts it to
/// three `double`s for the matrix builder `0x801C0BD0` with the `+0x7C`
/// destination, then hands the matrix to the holder with `0x8016A170`, blends
/// the `+0xDC` animation with `0x8016A150` and clears the holder's weight with
/// `0x8016A1A0(holder, 0)`.
///
/// # Original
/// - Ghidra: `FUN_80b201e0` at `0x80B201E0` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b201e0_FUN_80b201e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0x678`-byte actor; its position lives at `+0xAC`..`+0xB4`.
///
/// # Side effects
/// Rewrites the `+0x7C` matrix twice, attaches it to both holders and calls
/// two animation methods per holder.
///
/// # Safety
/// `actor` must be a live object with both holders constructed.
///
/// # Confidence
/// medium - every call and both position formulas are literal; the roles of
/// `0x80064AF0` and `0x8016A150` are `// inferred:` from their argument shape.
pub unsafe fn chain_chomp_stake_commit_holder_matrices_80b201e0(actor: usize) {
    let body = DBaseActor::at(actor);
    let wan_pile = DaEnWanPile::at(actor);
    // First holder (+0x544): actor position with a +16.0 y bias.
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    position[0] = body.pos().x().to_bits();
    position[1] = (read_f32(crate::platform::rel(F32_80B3274C)) + body.pos().y()).to_bits();
    position[2] = body.pos().z().to_bits();
    call3(D_ACTOR_CHANGE_POS_ANGLE, position.as_mut_ptr() as u32, 0, 1);
    call4_f64x3(
        PSMTX_TRANS,
        f32::from_bits(position[0]) as f64,
        f32::from_bits(position[1]) as f64,
        f32::from_bits(position[2]) as f64,
        body.matrix_addr(),
    );
    call2(SCN_LEAF_SET_LOCAL_MTX, wan_pile.unk_544_addr(), body.matrix_addr());
    call2(SCN_LEAF_SET_SCALE, wan_pile.unk_544_addr(), body.scale().addr);
    call2(SCN_LEAF_CALC, wan_pile.unk_544_addr(), 0);

    // Second holder (+0x550): the offset block at +0x55C..+0x564.
    let mut offset = crate::platform::GuestLocal::new( [0u32; 3]);
    offset[0] = (wan_pile.unk_55c() + read_f32(crate::platform::rel(F32_80B32728))).to_bits();
    offset[1] = (wan_pile.unk_560() + read_f32(crate::platform::rel(F32_80B3272C))).to_bits();
    offset[2] = (wan_pile.unk_564() + read_f32(crate::platform::rel(F32_80B32730))).to_bits();
    call3(D_ACTOR_CHANGE_POS_ANGLE, offset.as_mut_ptr() as u32, 0, 1);
    call4_f64x3(
        PSMTX_TRANS,
        f32::from_bits(offset[0]) as f64,
        f32::from_bits(offset[1]) as f64,
        f32::from_bits(offset[2]) as f64,
        body.matrix_addr(),
    );
    call2(SCN_LEAF_SET_LOCAL_MTX, wan_pile.unk_550_addr(), body.matrix_addr());
    call2(SCN_LEAF_SET_SCALE, wan_pile.unk_550_addr(), body.scale().addr);
    call2(SCN_LEAF_CALC, wan_pile.unk_550_addr(), 0);
}

/// Retracts the holder when a neighbouring object enters one of two modes.
///
/// The neighbour's `+0x38C` byte selects the case: mode `1` requires the
/// `0x80056CF0(neighbour, 0x1C)` probe to succeed *and* `0x80056BD0` to
/// return `0`, mode `2` requires only the probe. The shared retraction tests
/// the actor's `+0x394` object against the descriptor at `0x80B794B8` through
/// the `+0x28 -> +0x14` virtual chain; on a positive answer it decrements the
/// `+0x568` counter and enters the `0x80B794F8` state.
///
/// # Original
/// - Ghidra: `FUN_80b20300` at `0x80B20300` (332 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b20300_FUN_80b20300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0x678`-byte actor.
/// - `other`: the neighbouring object whose `+0x38C` mode drives the test.
///
/// # Side effects
/// May decrement `actor + 0x568` and switch the actor's state.
///
/// # Safety
/// Both objects must be live and `other + 0x38C` readable.
///
/// # Confidence
/// medium - the two mode branches and the retraction block are literal; the
/// role of `0x80056BD0` is `// unknown:` and the descriptor is only known by
/// its address.
pub unsafe fn chain_chomp_stake_count_down_on_player_status_1c_80b20300(actor: usize, other: usize) {
    let other_act = DActor::at(other);
    let wan_pile = DaEnWanPile::at(actor);
    let mode = other_act.kind();
    // observed 0x80B2031C/0x80B203B4: the `0x80056CF0` probe only runs in the
    // mode-1 and mode-2 arms; every other mode leaves through 0x80B20434.
    let retract = if mode == 1 {
        call2(DA_PL_BASE_IS_STATUS, other as u32, 0x1C) != 0 && call1(DA_PL_BASE_IS_MAME_ACTION, other as u32) == 0
    } else if mode == 2 {
        call2(DA_PL_BASE_IS_STATUS, other as u32, 0x1C) != 0
    } else {
        false
    };

    if retract {
        let embedded = actor + STATE_MGR;
        let getter = platform::read_u32(platform::read_u32(embedded) as usize + 0x28) as usize;
        let target = call1(getter, embedded as u32) as usize;
        let test = platform::read_u32(platform::read_u32(target) as usize + 0x14) as usize;
        if call2(test, target as u32, crate::platform::rel(DESC_80B794B8) as u32) != 0 {
            wan_pile.set_unk_568(((wan_pile.unk_568() as i32) - 1) as u32);
            switch_state(actor, crate::platform::rel(DESC_80B794F8));
        }
    }
}

/// Latches the actor into its "spawned" state once the `+0x654` object exists.
///
/// When `+0x650` is still zero and `0x80162D00(+0x654)` returns non-zero, the
/// helper `0x80B1D9B0` runs and `+0x650` is set to `1`. The latch is one-shot:
/// a non-zero `+0x650` short-circuits the whole body.
///
/// # Original
/// - Ghidra: `FUN_80b20450` at `0x80B20450` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b20450_FUN_80b20450.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0x678`-byte actor.
///
/// # Side effects
/// Calls the spawn helper and writes `actor + 0x650`.
///
/// # Safety
/// `actor` must be live and `+0x654` must hold a valid object handle.
///
/// # Confidence
/// high - the guard, the probe, the call and the store are literal.
pub unsafe fn chain_chomp_stake_call_80b1d9b0_on_linked_actor_once_80b20450(actor: usize) {
    let wan_pile = DaEnWanPile::at(actor);
    if wan_pile.unk_650() == 0 {
        let found = call1(F_MANAGER_SEARCH_BASE_BY_ID, wan_pile.unk_654());
        if found != 0 {
            // r3 = the object 0x80162D00 returned
            call1(crate::platform::rel(FN_80B1D9B0), found);
            wan_pile.set_unk_650(1);
        }
    }
}

/// Spawns a particle effect at the `+0x55C` offset block.
///
/// The three words at `+0x55C`..`+0x564` are copied verbatim (no float
/// arithmetic) into a stack vector and passed to `0x80092AD0` together with
/// the effect manager word at `0x80429D60`, a zero and `-1`.
///
/// # Original
/// - Ghidra: `FUN_80b204a0` at `0x80B204A0` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b204a0_FUN_80b204a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0x678`-byte actor.
///
/// # Side effects
/// One particle spawn; no local writes.
///
/// # Safety
/// The effect manager word and the vector must be readable.
///
/// # Confidence
/// medium - the copy and the call are literal; the manager's role is
/// `// inferred:` from the shared `0x80429D60` handle.
pub unsafe fn chain_chomp_stake_spawn_chain_effect_80b204a0(actor: usize) {
    let wan_pile = DaEnWanPile::at(actor);
    let position = crate::platform::GuestLocal::new( [
        wan_pile.unk_55c().to_bits(),
        wan_pile.unk_560().to_bits(),
        wan_pile.unk_564().to_bits(),
    ]);
    call4(
        D_EFF_ACTOR_MNG_CREATE_WAN_CHAIN_EFF,
        // observed 0x80B204CC: `lis r7,0x8043` + `lwz r3,-0x6118(r7)` =
        // 0x80429EE8, not the 0x80429D60 word used by the sound calls.
        platform::read_u32(DAT_80429EE8),
        position.as_ptr() as u32,
        0,
        0xFFFF_FFFF,
    );
}

/// Full destructor of the `0x678`-byte actor.
///
/// Releases the `+0x56C` node (`0x8007F810(-1)`), both animation holders at
/// `+0x550` and `+0x544` (`0x8016A340(-1)`), the model block at `+0x524`
/// (`0x80069060(-1)`) and the base actor (`0x80095130(actor, 0)`); a positive
/// mode then frees the storage with `0x80162920`.
///
/// # Original
/// - Ghidra: `FUN_80b20610` at `0x80B20610` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b20610_FUN_80b20610.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the actor being destroyed; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `actor`, unchanged.
///
/// # Safety
/// `actor` must be null or a fully constructed object of this class.
///
/// # Confidence
/// high - every release call, its sentinel argument and the mode test are
/// literal.
pub unsafe fn chain_chomp_stake_destroy_80b20610(actor: usize, mode: i32) -> usize {
    let wan_pile = DaEnWanPile::at(actor);
    if actor != 0 {
        call2(D_BG_CTR_DT, wan_pile.unk_56c_addr(), 0xFFFF_FFFF);
        call2(SMDL_DT, wan_pile.unk_550_addr(), 0xFFFF_FFFF);
        call2(SMDL_DT, wan_pile.unk_544_addr(), 0xFFFF_FFFF);
        call2(D_HEAP_ALLOCATOR_DT, wan_pile.unk_524_addr(), 0xFFFF_FFFF);
        call2(D_EN_DT, actor as u32, 0);
        if mode > 0 {
            call1(F_BASE_DL, actor as u32);
        }
    }
    actor
}

/// Deleting destructor of the `0x678`-byte actor.
///
/// Same guard/teardown shape as every other descriptor in this module: the
/// object is cleared through `0x8015F800(object, 0)` and, when the mode is
/// positive, its storage is released through `0x802B9280`.
///
/// # Original
/// - Ghidra: `FUN_80b20860` at `0x80B20860` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b20860_FUN_80b20860.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: the object being destroyed; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `state`, unchanged.
///
/// # Safety
/// `state` must be null or a live object of this class.
///
/// # Confidence
/// high - the guard, both calls and the mode test are literal.
pub unsafe fn s_f_state_id_da_en_wan_pile_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// First argument-swapping forwarder of the `0x80B20980` skeleton.
///
/// # Original
/// - Ghidra: `FUN_80b20980` at `0x80B20980` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b20980_FUN_80b20980.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - the reshuffle is literal; the target and the words' roles are not
/// established.
pub unsafe fn s_f_state_id_da_en_wan_pile_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second argument-swapping forwarder, identical to [`s_f_state_id_da_en_wan_pile_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80b209b0` at `0x80B209B0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b209b0_FUN_80b209b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - same literal reshuffle as [`s_f_state_id_da_en_wan_pile_execute_state`]; only the address differs.
pub unsafe fn s_f_state_id_da_en_wan_pile_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Constructs the `0x660`-byte `wanwan` actor.
///
/// The body runs the base constructor, installs class vtable `0x80B6BC58`,
/// builds the `+0x524` model block, clears `+0x540`, constructs the two
/// placement holders `+0x544` and `+0x550`, sets `+0x568 = 3`, constructs the
/// `+0x56C` rectangle animator and clears `+0x650`/`+0x654`.
///
/// # Original
/// - Ghidra: `FUN_80b1fd30` at `0x80B1FD30` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1fd30_FUN_80b1fd30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x660` bytes and initialises four sub-objects.
///
/// # Safety
/// The allocator, the base constructor and all three sub-object constructors
/// must be callable.
///
/// # Confidence
/// high - the size, the vtable and every store are literal; the `wanwan`
/// identity comes from the sibling binder's `g3d/wanwan.brres` string.
pub unsafe fn da_en_wan_pile_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x660) as usize;
    let wan_pile = DaEnWanPile::at(actor as usize);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + VPTR, crate::platform::rel(VTABLE_80B6BC58) as u32);
        call1(D_HEAP_ALLOCATOR_CT, wan_pile.unk_524_addr());
        wan_pile.set_unk_540(0);
        call1(SMDL_CT, wan_pile.unk_544_addr());
        call1(SMDL_CT, wan_pile.unk_550_addr());
        wan_pile.set_unk_568(3);
        call1(D_BG_CTR_CT, wan_pile.unk_56c_addr());
        wan_pile.set_unk_650(0);
        wan_pile.set_unk_654(0);
    }
    actor
}

/// Binds the `g3d/wanwan.brres` model and the `wanwan_kui` /
/// `wanwan_chain_ring` nodes to the two placement holders.
///
/// The `+0x524` model block is initialised against bank `0x80377C48` and the
/// model is resolved through `0x800DF180` from the archive word at
/// `0x8042A038 + 4`. Each node lookup is passed to `0x8016A3A0` and committed
/// with `0x80064BD0`; the block is then released with `0x800690E0`.
///
/// # Original
/// - Ghidra: `FUN_80b1ff30` at `0x80B1FF30` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1ff30_FUN_80b1ff30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `wanwan` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x540`, both placements and the model block.
///
/// # Safety
/// The archive and model must exist and both holder addresses must be valid.
///
/// # Confidence
/// high - both node names, the model file, the two bind calls and the release
/// are literal.
pub unsafe fn chain_chomp_stake_bind_two_models_80b1ff30(this: usize) {
    let wan_pile = DaEnWanPile::at(this);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        wan_pile.unk_524_addr(),
        0xFFFF_FFFF,
        platform::read_u32(DATA_80377C48),
        0,
        0x20,
    );
    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(DATA_8042A038).wrapping_add(4),
        crate::platform::rel(STR_WANWAN) as u32,
        crate::platform::rel(MODEL_WANWAN) as u32,
    );
    wan_pile.set_unk_540(model);
    // observed: both lookups are `bl 0x80239E30` (the model lookup), not
    // 0x8023A0B0.
    let joint = crate::platform::GuestLocal::new( [call2(
        RES_FILE_GET_RES_MDL,
        (this + DaEnWanPile::OFFSET_UNK_540) as u32,
        crate::platform::rel(JOINT_WANWAN_KUI) as u32,
    )]);
    call6(
        SMDL_CREATE,
        wan_pile.unk_544_addr(),
        joint.as_ptr() as u32,
        wan_pile.unk_524_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, wan_pile.unk_544_addr());
    let ring = crate::platform::GuestLocal::new( [call2(
        RES_FILE_GET_RES_MDL,
        (this + DaEnWanPile::OFFSET_UNK_540) as u32,
        crate::platform::rel(JOINT_WANWAN_CHAIN) as u32,
    )]);
    call6(
        SMDL_CREATE,
        wan_pile.unk_550_addr(),
        ring.as_ptr() as u32,
        wan_pile.unk_524_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, wan_pile.unk_550_addr());
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, wan_pile.unk_524_addr());
}

// --- 132b.13 `0x80B20010` proximity effect `0xBD` at the bucket edge --------

/// Spawns effect `0xBD` at a point offset from the actor's x position.
///
/// `0x80096240(this, this + 0xAC)` classifies the position and returns a small
/// index; the record is `{ x + table[index], y + 12.0, 1500.0 }` with the
/// `f32[?]` table at `0x80B32760` and then `0x80064610(0xBD, 0, &record, 0, 0)`.
///
/// # Original
/// - Ghidra: `FUN_80b20010` at `0x80B20010` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b20010_FUN_80b20010.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the emitter; `+0xAC..+0xB4` position.
///
/// # Side effects
/// One position query and one effect spawn.
///
/// # Safety
/// `this` must be live; `0x80096240` dereferences the stage data behind the
/// position it is handed.
///
/// # Confidence
/// medium - the record, the two offsets and the effect id are literal; the index
/// returned by `0x80096240` selects among entries of `0x80B32760` whose count
/// the export does not bound.
pub unsafe fn chain_chomp_stake_construct_actor_bd_80b20010(this: usize) -> u32 {
    let body = DBaseActor::at(this);
    let index = call2(D_EN_GET_PL_L_RFLAG, this as u32, body.pos().addr) as i32;
    let mut record = crate::platform::GuestLocal::at_frame(8, [0f32; 3]);
    record[0] = body.pos().x()
        + read_f32(crate::platform::rel(0x80B3_2760usize).wrapping_add((index as isize * 4) as usize));
    record[1] = (body.pos().y() as f64 + read_f32(crate::platform::rel(0x80B3_2768)) as f64) as f32;
    record[2] = read_f32(crate::platform::rel(0x80B3_2738));
    call5(D_ACTOR_CONSTRUCT, 0xBD, 0, record.as_ptr() as u32, 0, 0)
}
