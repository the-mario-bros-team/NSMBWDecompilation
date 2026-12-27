//! daEnWrturn_c: the kanaami wrench-turn enemy in src/enemies/wrturn.rs (base dEn_c, size 0x8D0, vtable 0x80B6D6E8).
//! It spins a ring of seventeen child objects around the actor: the spin angle is advanced by a signed table delta each frame.
//! Four player slots take part; a player near the spin gets a hit flag and a per-player offset.
//! Two placement variants (variant 0 and variant 1) pick the table, the rotate arm and the effect ids.
//! States: Wait and Move (registered by register_wrturn_states, both using callback 0x80B289A0).
//! Start at da_en_wrturn_execute_state_move (the per-frame spin and finish) and wrturn_place_child_objects_80b28100 (child placement); the actor is built by da_en_wrturn_c_class_init_80b27290.

#![allow(unused_imports)]

use crate::game::enemies::*;

/// Module data at `0x80B6_D6D0`.
const STR_KANAAMI_D6D0: u32 = 0x80B6_D6D0;
/// Module data at `0x80B6_D6B8`.
const STR_KANAAMI_BRRES: u32 = 0x80B6_D6B8;
/// Module data at `0x80B6_D6D8`.
const STR_KANAAMI_SMALL_D6D8: u32 = 0x80B6_D6D8;
/// Module data at `0x80B7_9930`.
const TOKEN_80B79930: u32 = 0x80B7_9930;
/// Module data at `0x80B3_2C5C`.
const F32_80B32C5C: usize = 0x80B3_2C5C;
/// Module data at `0x80B3_2C60`.
const F32_80B32C60: usize = 0x80B3_2C60;
/// Module data at `0x80B3_2C24`.
const F32_80B32C24: usize = 0x80B3_2C24;
/// Module data at `0x80B3_2C64`.
const F32_80B32C64: usize = 0x80B3_2C64;
/// Module data at `0x80B3_2C68`.
const F32_80B32C68: usize = 0x80B3_2C68;
/// Module data at `0x80B3_2C34`.
const F32_80B32C34: usize = 0x80B3_2C34;
/// Module data at `0x8037_7C48`.
const PTR_80377C48: usize = 0x8037_7C48;
/// Module data at `0x8042_A038`.
const PTR_8042A038: usize = 0x8042_A038;
/// Module data at `0x80B3_2BDC`.
const TOKEN_80B32BDC: u32 = 0x80B3_2BDC;
/// Module data at `0x80B3_2C48`.
const TABLE_80B32C48: usize = 0x80B3_2C48;
/// Module data at `0x80B3_2C50`.
const TABLE_80B32C50: usize = 0x80B3_2C50;
/// Module data at `0x80B3_2C58`.
const TABLE_80B32C58: usize = 0x80B3_2C58;
/// Module data at `0x8042_9DD0`.
const PTR_80429DD0: usize = 0x8042_9DD0;
/// Module data at `0x8042_9D60`.
const PTR_80429D60: usize = 0x8042_9D60;
/// Module data at `0x80B3_2C7C`.
const TABLE_80B32C7C: usize = 0x80B3_2C7C;
/// Module data at `0x80B3_2C80`.
const TABLE_80B32C80: usize = 0x80B3_2C80;
/// Module data at `0x80B3_2C70`.
const F64_80B32C70: usize = 0x80B3_2C70;
/// Module data at `0x80B6_D6E8`.
const VTABLE_80B6D6E8: u32 = 0x80B6_D6E8;
/// Module data at `0x8031_5BF8`.
const VTABLE_80315BF8: u32 = 0x8031_5BF8;
/// Module data at `0x80A0_0200`.
const THUNK_80A00200: u32 = 0x80A0_0200;
use crate::game::layouts::{DActor, DBaseActor, DaEnWrturn, DaPlBase, WrturnChild, WrturnObject, WrturnOffset, WrturnSlot};

/// `dCc_c::set( dActor_c*, sCcDatNewF*, unsigned char )`.
const D_CC_SET_8008C440: usize = 0x8008_C440;
/// `dAcPy_c::setAmiRollAction( mVec3_c* )`.
const D_AC_PY_SET_AMI_ROLL_ACTION: usize = 0x8013_36E0;
/// `dAcPy_c::setAmiRollPos( short, float )`.
const D_AC_PY_SET_AMI_ROLL_POS_80133860: usize = 0x8013_3860;
/// `dAcPy_c::setAmiRollPos( short, float, mVec3_c& )`.
const D_AC_PY_SET_AMI_ROLL_POS: usize = 0x8013_3950;
/// `dAcPy_c::endAmiRollAction( short )`.
const D_AC_PY_END_AMI_ROLL_ACTION: usize = 0x8013_39E0;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const STR_KANAAMI: u32 = STR_KANAAMI_D6D0;
const STR_G3D_KANAAMI_BRRES: u32 = STR_KANAAMI_BRRES;
const STR_KANAAMI_SMALL: u32 = STR_KANAAMI_SMALL_D6D8;
const STATE_WAIT: u32 = TOKEN_80B79930;
const F_1: usize = 0x80B3_2C34;
const F_0_003906: usize = 0x80B3_2C78;
const F_0_4: usize = F32_80B32C5C;
const F_16380: usize = F32_80B32C60;
const F_96: usize = F32_80B32C24;
const F_0_1: usize = F32_80B32C64;
const F_0_0625: usize = F32_80B32C68;
const F_1_2: usize = F32_80B32C34;
const STATE_WAIT_2: u32 = 0x80B7_9930;
const STR_DA_EN_WRTURN_C_STATE_ID_WAIT: u32 = 0x80B6_D9C8;
const STATE_MOVE: u32 = 0x80B7_9970;
const STR_DA_EN_WRTURN_C_STATE_ID_MOVE: u32 = 0x80B6_D9E4;


/// Refreshes the per-player short for each active player in player_mask: it passes the player
/// object and the shared angle (raw_angle) to the player's angle setter.
///
/// # Original
/// - Ghidra: `FUN_80b28310` at `0x80B28310` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b28310_FUN_80b28310.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x8C4` starts a four-byte player mask and `+0x8B4`
///   is the signed short written for each active slot.
///
/// # Side effects
/// For each non-zero mask byte, resolves the player through `0x8005F900(i)`
/// and forwards `(player, +0x8B4)` to `0x801339E0`.
///
/// # Safety
/// The player manager behind `0x8005F900` must be live.
///
/// # Confidence
/// high - the four-iteration loop and both calls are literal.
pub unsafe fn wrturn_end_masked_players_ami_roll_80b28310(this: usize) {
    let wrturn = DaEnWrturn::at(this);
    let mut i: usize = 0;
    loop {
        if crate::game::layouts::DaEnWrturn::at(this).player_mask_at_u8(i) != 0 {
            let value = (wrturn.raw_angle() as u16) as i16 as i32 as u32;
            let player = call1(DA_PY_MNG_GET_PLAYER, i as u32);
            call2(D_AC_PY_END_AMI_ROLL_ACTION, player, value);
        }
        i += 1;
        if i >= 4 {
            break;
        }
    }
}

/// Loads the kanaami model and its small node, creates the model with the heap, and installs the
/// three-entry controller table on the rotator at +0x148.
///
/// # Original
/// - Ghidra: `FUN_80b27c10` at `0x80B27C10` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b27c10_FUN_80b27c10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x524` is the archive chunk, `+0x540` the model,
///   `+0x544` the node holder.
///
/// # Side effects
/// Loads `g3d/kanaami.brres`, binds the `kanaami_small` node with size `0x20`,
/// commits the holder, and installs the `0x80B32BDC` controller table on
/// `+0x148` with three entries.
///
/// # Safety
/// The archive handle at `0x8042A038` and the model/controller managers must
/// be live.
///
/// # Confidence
/// high - all three names and the controller install are literal.
pub unsafe fn da_en_wrturn_init_s(this: usize) {
    let wrturn = DaEnWrturn::at(this);
    let act = DActor::at(this);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        wrturn.heap_addr(),
        0xFFFF_FFFF,
        platform::read_u32(PTR_80377C48),
        0,
        0x20,
    );
    let archive = platform::read_u32(PTR_8042A038);
    let model = call3(
        D_RES_GET_RES,
        archive + 4,
        rel(STR_KANAAMI),
        rel(STR_G3D_KANAAMI_BRRES),
    );
    wrturn.set_res_file(model);
    let mut node = GuestLocal::new(call2(
        RES_FILE_GET_RES_MDL,
        (this + 0x540) as u32,
        rel(STR_KANAAMI_SMALL),
    ));
    call6(
        MDL_CREATE,
        wrturn.small_mdl_addr(),
        node.as_mut_ptr() as u32,
        wrturn.heap_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_MAP_OBJ, wrturn.small_mdl_addr());
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, wrturn.heap_addr());
    call4(
        D_CC_SET_8008C440,
        act.cc().addr,
        this as u32,
        rel(TOKEN_80B32BDC),
        3,
    );
}

// --- The fourteen `0x80B20000` bucket rows ----------------------------------

/// Places the tile grid for the current variant: it walks rows and columns from grid_x and grid_y
/// and calls the tile setter for each cell with the tile id from the variant's table.
///
/// # Original
/// - Ghidra: `FUN_80b27ce0` at `0x80B27CE0` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b27ce0_FUN_80b27ce0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x8AC` selects the grid dimensions, `+0x72C`/`+0x730`
///   are the truncating start coordinates.
/// - `variation`: tile-id index, `0`/`1` at the two call sites.
///
/// # Side effects
/// Calls `0x80077860(scene, x & 0xFFFF, -(y & 0xFFFF) & 0xFFFF, 0, tile)` for
/// every cell; `x` advances by `0x10` per cell and `y` drops by `0x10` per row.
///
/// # Safety
/// `this` must be live and the scene manager at `0x80429DD0` initialised.
///
/// # Confidence
/// medium - the loop bounds and the tile read are literal; the callee's grid
/// semantics and the `+0x8AC` table roles are inferred from this cluster.
pub unsafe fn da_en_wrturn_bg_update(this: usize, variation: i32) {
    let wrturn = DaEnWrturn::at(this);
    let start_x = crate::rel_fill::fctiwz(wrturn.grid_x());
    let mut y = crate::rel_fill::fctiwz(wrturn.grid_y());
    let bound = |table: usize| {
        let offset = wrturn.variant() << 2;
        platform::read_u32((rel(table) as u32).wrapping_add(offset) as usize) as i32
    };
    let tile_addr = (rel(TABLE_80B32C58) as u32).wrapping_add((variation as u32) << 1);
    let mut row = 0;
    while row < bound(TABLE_80B32C48) {
        // observed 0x80B27D34/0x80B27D84: `mr r29,r31` once before the loop and
        // `mr r31,r29` after every row, so each row restarts at the same x.
        let mut x = start_x;
        // observed: the row start negates the low half of `y` once and reuses it
        // for every cell.
        let neg_y = ((y as u32) & 0xFFFF).wrapping_neg();
        let mut col = 0;
        while col < bound(TABLE_80B32C50) {
            let scene = platform::read_u32(PTR_80429DD0);
            let tile = platform::read_u16(tile_addr as usize) as u32;
            let _ = call5(
                D_BG_BG_UNIT_CHANGE,
                scene,
                (x as u32) & 0xFFFF,
                neg_y & 0xFFFF,
                0,
                tile,
            );
            x = x.wrapping_add(0x10);
            col += 1;
        }
        y = y.wrapping_sub(0x10);
        row += 1;
    }
}

/// Calls the per-slot relay for each of the seventeen child handles, stopping at the first empty
/// handle.
///
/// # Original
/// - Ghidra: `FUN_80b28080` at `0x80B28080` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b28080_FUN_80b28080.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor.
/// - `angle`: signed angle forwarded unchanged to every slot.
///
/// # Side effects
/// For each of the `0x11` slots, stops at the first null `+0x6E8` word, else
/// calls `0x80B27ED0(this, angle, i)`.
///
/// # Safety
/// `this` must be live; the callee dereferences the slot table.
///
/// # Confidence
/// medium - the seventeen-iteration loop and the null test are literal; the
/// callee's own body is untranslated, so its slot contract is inferred.
pub unsafe fn wrturn_reposition_child_slots_until_empty_80b28080(this: usize, angle: i32) {
    let mut slot = this;
    let mut i: u32 = 0;
    while i < 0x11 {
        if WrturnSlot::at(slot as usize).unk_6e8() == 0 {
            return;
        }
        let _ = call3(rel(W137_FN_80B27ED0), this as u32, angle as u32, i);
        i += 1;
        slot += 4;
    }
}

/// For each active player, computes the player's offset from the slot's delta and base position,
/// then sends the player an angle and a spin value.
///
/// # Original
/// - Ghidra: `FUN_80b281c0` at `0x80B281C0` (332 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b281c0_FUN_80b281c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x8C4` is the four-player mask, `+0x8AC` the placement
///   variant, `+0x8B4` the shared angle.
///
/// # Side effects
/// For each occupied slot, projects the `+0x744`/`+0x754`/`+0x764` record
/// through `0x800BC070`, offsets it by `+0x738..+0x740` and forwards it through
/// `0x80133950` (variant 1) or `0x80133860` (variant 0) together with
/// `0x80B27DC0`'s ignored conversion.
///
/// # Safety
/// The player manager and the `+0x584` holder must be live.
///
/// # Confidence
/// medium - the loop, the mask test and every offset are literal; the two
/// `main.dol` setters are inferred from their argument shape.
pub unsafe fn wrturn_set_masked_players_ami_roll_pos_80b281c0(this: usize) {
    let wrturn = DaEnWrturn::at(this);
    let body = DBaseActor::at(this);
    let variant = wrturn.variant();
    let mut i: usize = 0;
    let mut slot = this;
    while i < 4 {
        if crate::game::layouts::DaEnWrturn::at(this).player_mask_at_u8(i) != 0 {
            if variant == 1 {
                let mut source = GuestLocal::at_frame(
                    0x14,
                    [
                        WrturnSlot::at(slot as usize).unk_744().to_bits(),
                        WrturnSlot::at(slot as usize).unk_754(),
                        WrturnSlot::at(slot as usize).unk_764(),
                    ],
                );
                let projected = GuestLocal::at_frame_unwritten(8, [0u32; 3]);
                let _ = call3(
                    W137_FN_800BC070,
                    wrturn.rotator_addr(),
                    source.as_mut_ptr() as u32,
                    projected.as_mut_ptr() as u32,
                );
                let mut out = GuestLocal::at_frame(
                    8,
                    [
                        (f32::from_bits(projected[0]) + wrturn.base_x()).to_bits(),
                        (f32::from_bits(projected[1]) + wrturn.base_y()).to_bits(),
                        (f32::from_bits(projected[2]) + wrturn.base_z()).to_bits(),
                    ],
                );
                let player = call1(DA_PY_MNG_GET_PLAYER, i as u32);
                let angle = (body.angle().y() as u16) as i16 as i32 as u32;
                // observed: 0x80B27DC0's f1 result is still in f1 for the next call.
                let spin = crate::platform::guest_fn!(
                    rel(W137_FN_80B27DC0),
                    fn(f32, u32, u32) -> f32
                )(
                    WrturnSlot::at(slot as usize).unk_744(), this as u32, angle
                );
                let _ = crate::platform::guest_fn!(
                    D_AC_PY_SET_AMI_ROLL_POS,
                    fn(u32, u32, u32, f32) -> u32
                )(
                    player,
                    (wrturn.raw_angle() as u16) as i16 as i32 as u32,
                    out.as_mut_ptr() as u32,
                    spin,
                );
            } else {
                let player = call1(DA_PY_MNG_GET_PLAYER, i as u32);
                let angle = (body.angle().y() as u16) as i16 as i32 as u32;
                // observed: 0x80B27DC0's f1 result is still in f1 for the next call.
                let spin = crate::platform::guest_fn!(
                    rel(W137_FN_80B27DC0),
                    fn(f32, u32, u32) -> f32
                )(
                    WrturnSlot::at(slot as usize).unk_744(), this as u32, angle
                );
                let _ = crate::platform::guest_fn!(
                    D_AC_PY_SET_AMI_ROLL_POS_80133860,
                    fn(u32, u32, f32) -> u32
                )(
                    player,
                    (wrturn.raw_angle() as u16) as i16 as i32 as u32,
                    spin,
                );
            }
        }
        i += 1;
        slot += 4;
    }
}

/// Resets the spin angle, the angle sum and the four player flags, rebuilds the tile grid, and
/// plays the break-in effect (0x2F2 for variant 1, 0x2F1 otherwise) at the copied position.
///
/// # Original
/// - Ghidra: `FUN_80b283b0` at `0x80B283B0` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b283b0_FUN_80b283b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor.
///
/// # Side effects
/// Clears `+0x8B4`, `+0x8B0` and the four `+0x8BC..+0x8BF` flags, calls
/// [`da_en_wrturn_bg_update`]`(this, 1)`, then emits effect `0x2F2` (variant 1) or
/// `0x2F1` (variant 0) from the copied position.
///
/// # Safety
/// The effect manager and the `+0x584` holder must be live.
///
/// # Confidence
/// medium - every store, both effect ids and the variant test are literal; the
/// effect ids' semantics are inferred from the surrounding block.
pub unsafe fn da_en_wrturn_initialize_state_move(this: usize) {
    let wrturn = DaEnWrturn::at(this);
    let body = DBaseActor::at(this);
    wrturn.set_raw_angle(0);
    wrturn.set_angle_sum(0);
    crate::platform::call2(crate::platform::rel(0x80B2_7CE0usize), this as u32, 1);
    wrturn.set_player_flag(0);
    wrturn.set_player_flag_1(0);
    wrturn.set_player_flag_2(0);
    wrturn.set_player_flag_3(0);

    let manager = platform::read_u32(PTR_80429D60);
    let mut copy = GuestLocal::new([0u32; 2]);
    let _ = call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        copy.as_mut_ptr() as u32,
        body.pos().addr,
    );
    if wrturn.variant() == 1 {
        let _ = call4(
            SND_OBJCT_CMN_MAP_START_SOUND,
            manager,
            0x2F2,
            copy.as_mut_ptr() as u32,
            0,
        );
    } else {
        let _ = call4(
            SND_OBJCT_CMN_MAP_START_SOUND,
            manager,
            0x2F1,
            copy.as_mut_ptr() as u32,
            0,
        );
    }
}

/// Advances the spin by a signed table delta each frame, accumulates the delta magnitude, marks hit
/// players when a threshold is reached, relays the player and child placement, and on a full turn
/// resets the angle, plays the finish effect (variant 1), and calls the class's virtual slot 0xD4
/// with the turn token.
///
/// # Original
/// - Ghidra: `FUN_80b28480` at `0x80B28480` (656 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b28480_FUN_80b28480.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x8AC` selects the placement variant, `+0x8B8` the spin
///   direction, `+0x8B4`/`+0x8B0` the raw and accumulated angles.
///
/// # Side effects
/// Advances the angle by `+/-512` from `0x80B32C7C`/`0x80B32C80`, accumulates
/// `|delta|`, sets the per-player hit byte `+0x1035`, relays
/// [`wrturn_set_masked_players_ami_roll_pos_80b281c0`]/[`wrturn_reposition_child_slots_until_empty_80b28080`], and on a full turn resets the angle, emits
/// `0x2F3` and dispatches the `+0xD4` class slot with `0x80B79930`.
///
/// # Safety
/// The actor, its class vtable and the player manager must be live.
///
/// # Confidence
/// medium - every offset, both delta tables and the reset path are literal; the
/// `0x800212C0` mode values and the effect ids are inferred from this cluster.
pub unsafe fn da_en_wrturn_execute_state_move(this: usize) {
    let wrturn = DaEnWrturn::at(this);
    let body = DBaseActor::at(this);
    // observed: the listing starts with the `+0x8AC` test; there is no
    // `+0x734`/`+0x73E`/0x800212C0 attach gate here (that gate is
    // 0x80B29450's, in `objects/blocks/wood_box.rs`).
    // observed: `+0x8AC` selects between the two signed delta tables.
    let variant = wrturn.variant();
    let direction = wrturn.spin_dir() as usize;
    let delta = if variant == 1 {
        platform::read_u16(rel(TABLE_80B32C7C) + direction * 2) as i16 as i32
    } else {
        platform::read_u16(rel(TABLE_80B32C80) + direction * 2) as i16 as i32
    };

    let raw_angle = (wrturn.raw_angle() as u16) as i16;
    wrturn.set_raw_angle((raw_angle.wrapping_add(delta as i16) as u16) as i16);
    let heading = (body.angle().y() as u16) as i16;
    body.angle().set_y((heading.wrapping_add(delta as i16) as u16) as i16);
    let magnitude = call1(ABS, delta as u32);
    wrturn.set_angle_sum(wrturn.angle_sum().wrapping_add(magnitude));
    if variant == 1 {
        wrturn.set_angle_copy((wrturn.raw_angle() as u16));
    }

    let mut level: u32 = 0;
    if wrturn.variant() == 1 {
        let total = (call1(
            ABS,
            (wrturn.raw_angle() as u16) as i16 as i32 as u32,
        ) as u16) as u32;
        if total >= 0x071C {
            level = 1;
        }
        if total >= 0x2000 {
            level = 2;
        }
    } else {
        let total = wrturn.angle_sum();
        if total >= 0x071C {
            level = 1;
        }
        if total >= 0x2000 {
            level = 2;
        }
    }

    if level != 0 {
        let mut i: usize = 0;
        while i < 4 {
            if crate::game::layouts::DaEnWrturn::at(this).player_mask_at_u8(i) != 0
                && crate::game::layouts::DaEnWrturn::at(this).player_flag_at_u8(i) == 0
            {
                let player = call1(DA_PY_MNG_GET_PLAYER, i as u32) as usize;
                let player_obj = DaPlBase::at(player as usize);
                if crate::game::layouts::DaEnWrturn::at(this).player_1035_at_u8(i) == 1 {
                    player_obj.set_unk_1035(2);
                    crate::game::layouts::DaEnWrturn::at(this).set_player_flag_at_u8(i, 1);
                } else if level == 2 {
                    player_obj.set_unk_1035(1);
                    crate::game::layouts::DaEnWrturn::at(this).set_player_flag_at_u8(i, 1);
                }
            }
            i += 1;
        }
    }

    platform::in_frame(rel(0x80B2_81C0u32), || {
        wrturn_set_masked_players_ami_roll_pos_80b281c0(this)
    });
    platform::in_frame(rel(0x80B2_8080u32), || {
        wrturn_reposition_child_slots_until_empty_80b28080(
            this,
            (wrturn.raw_angle() as u16) as i16 as i32,
        )
    });

    let finished = if wrturn.variant() == 1 {
        (call1(
            ABS,
            (wrturn.raw_angle() as u16) as i16 as i32 as u32,
        ) as u16) as u32
            >= 0x8000
    } else {
        wrturn.angle_sum() >= 0x8000
    };

    if finished {
        wrturn.set_raw_angle(0x8000u16 as i16);
        wrturn.set_angle_sum(0);
        platform::in_frame(rel(0x80B2_7CE0u32), || da_en_wrturn_bg_update(this, 0));
        let _ = call1(rel(W137_FN_80B28310), this as u32);
        let _ = call2(
            rel(W137_FN_80B28100),
            this as u32,
            (wrturn.raw_angle() as u16) as i16 as i32 as u32,
        );
        wrturn.set_player_flag(0);
        wrturn.set_player_flag_1(0);
        wrturn.set_player_flag_2(0);
        wrturn.set_player_flag_3(0);
        let heading_abs = call1(
            ABS,
            (body.angle().y() as u16) as i16 as i32 as u32,
        );
        if (heading_abs as i32) < 0x4000 {
            body.angle().set_y(0);
        } else {
            body.angle().set_y((0x8000 as u16) as i16);
        }

        if wrturn.variant() == 1 {
            let manager = platform::read_u32(PTR_80429D60);
            let mut copy = GuestLocal::at_frame_unwritten(8, [0u32; 2]);
            let _ = call2(
                D_AUDIO_CVT_SND_OBJCT_POS,
                copy.as_mut_ptr() as u32,
                body.pos().addr,
            );
            let _ = call4(
                SND_OBJCT_CMN_MAP_START_SOUND,
                manager,
                0x2F3,
                copy.as_mut_ptr() as u32,
                0,
            );
        }

        let _ = call2(
            vmethod(this, 0x60, 0xD4),
            this as u32,
            rel(STATE_WAIT),
        );
    }
}

// --- 132b.16 `0x80B28100` seventeen-slot child placement --------------------

/// Places the seventeen child objects: each gets a heading from the base angle plus its slot bias,
/// its height, cleared word, unit scales and a callback, then the queued transforms are committed.
///
/// # Original
/// - Ghidra: `FUN_80b28100` at `0x80B28100` (188 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b28100_FUN_80b28100.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the parent; `+0x6E8` the seventeen handles, `+0x884` the seventeen
///   `s16` angles, `+0x840` the seventeen heights.
/// - `angle`: base heading added to every per-slot angle (`r4`; the export
///   prints `void` because `_savegpr_24` is modelled as a 64-bit return).
///
/// # Side effects
/// Writes six fields per occupied child and commits the scene.
///
/// # Safety
/// Every resolved child must be a live actor with a valid `+0x184` callback
/// slot.
///
/// # Confidence
/// high - the `0x11` iteration count, both strides and every store are literal;
/// the incoming `r4` is recovered from `mr r26,r4` in the prologue.
pub unsafe fn wrturn_place_child_objects_80b28100(this: usize, angle: i32) {
    for slot in 0..0x11usize {
        let handle = crate::game::layouts::DaEnWrturn::at(this).child_handles_at(slot);
        if handle == 0 {
            continue;
        }
        let child = call1(F_MANAGER_SEARCH_BASE_BY_ID, handle) as usize;
        if child == 0 {
            continue;
        }
        let local = crate::game::layouts::DaEnWrturn::at(this).slot_angle_bias_at_u16(slot) as i16 as i32;
        WrturnChild::at(child).set_angle_y((angle.wrapping_add(local)) as i16);
        WrturnChild::at(child).set_pos_y(f32::from_bits(crate::game::layouts::DaEnWrturn::at(this).slot_height_at(slot)));
        WrturnChild::at(child).set_unk_524(0);
        WrturnChild::at(child).set_scale_x(ro_f32(F_1));
        WrturnChild::at(child).set_scale_y(ro_f32(F_1));
        WrturnChild::at(child).set_scale_z(ro_f32(F_1));
        WrturnChild::at(child).set_callback(0x8009_5950);
    }
    call1(W150_FN_80044AC0, 0);
}

// --- 133b.17 `0x80B27ED0` per-slot relay -------------------------------------

/// Re-heads one child from the base angle and slot bias and re-places it from the parent: the
/// rotate arm (variant 1) rotates the slot offset, the other arm uses a cosine/sine pair on the
/// radii; both arms then set the child's scale to the speed from wrturn_scale_factor_from_angle_80b27dc0.
///
/// # Original
/// - Ghidra: `FUN_80b27ed0` at `0x80B27ED0` (432 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b27ed0_FUN_80b27ed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the relay parent; `+0x6E8` the scene-handle table, `+0x738` the
///   base position, `+0x884` the per-slot angle bias, `+0x8AC` the transform
///   selector.
/// - `angle`: heading to write (incoming `r4`, a signed halfword).
/// - `slot`: slot index (incoming `r5`).
///
/// # Side effects
/// Writes the target's `+0x102`, `+0xAC`/`+0xB0`/`+0xB4` and `+0xDC`/`+0xE0`/
/// `+0xE4`.
///
/// # Safety
/// The scene handle must resolve, and each of the three tables must cover the
/// requested `slot`.
///
/// # Confidence
/// medium - the two position arms, the three speed stores and the two `qr3`
/// loads are literal in the raw stream. The `qr3` loads widen the **incoming**
/// `r4` angle (`sth r28` before `psq_l`), not the `+0x102` heading the
/// specification assumed; the rotate arm does write y as well. Field roles other
/// than the position are `// inferred:`.
pub unsafe fn wrturn_reposition_child_slot_80b27ed0(this: usize, angle: i16, slot: u32) {
    let wrturn = DaEnWrturn::at(this);
    let body = DBaseActor::at(this);
    let handle = crate::game::layouts::DaEnWrturn::at(this).child_handles_at(slot as usize);
    let target = call1(F_MANAGER_SEARCH_BASE_BY_ID, handle) as usize;
    if target == 0 {
        return;
    }

    let bias = crate::game::layouts::DaEnWrturn::at(this).slot_angle_bias_at_u16(slot as usize) as i16;
    WrturnChild::at(target).set_angle_y((angle.wrapping_add(bias)) as i16);

    let offset = this + slot as usize * 4;
    let offset_obj = WrturnOffset::at(offset as usize);
    if wrturn.variant() == 1 {
        let mut local = GuestLocal::new([
            offset_obj.unk_774().to_bits(),
            offset_obj.unk_7b8(),
            offset_obj.unk_7fc().to_bits(),
        ]);
        let mut rotated = GuestLocal::new([0u32; 3]);
        call3(
            W137_FN_800BC070,
            wrturn.rotator_addr(),
            local.as_mut_ptr() as u32,
            rotated.as_mut_ptr() as u32,
        );
        WrturnChild::at(target).set_pos_x(wrturn.base_x() + f32::from_bits(rotated[0]));
        WrturnChild::at(target).set_pos_y(wrturn.base_y() + f32::from_bits(rotated[1]));
        WrturnChild::at(target).set_pos_z(wrturn.base_z() + f32::from_bits(rotated[2]));
    } else {
        let radius_x = offset_obj.unk_774();
        let radius_z = offset_obj.unk_7fc();
        // observed: both `qr3` loads widen the incoming `angle` (the `sth r28`
        // copies), not the `+0x102` heading the body has just written.
        let phase = angle as u16 as f32 * ro_f32(F_0_003906);
        let cosine = w141_cos16(phase);
        let sine = w141_sin16(phase);
        WrturnChild::at(target).set_pos_x(wrturn.base_x() + (cosine * radius_x + sine * radius_z));
        WrturnChild::at(target).set_pos_z(wrturn.base_z() + (cosine * radius_z - sine * radius_x));
    }

    // observed: r3 is `this` (`mr r3,r27`) and r4 the yaw at the call.
    let speed = w151_radius_speed(
        offset_obj.unk_774(),
        this as u32,
        (body.angle().y() as u16) as i16 as i32,
    );
    WrturnChild::at(target).set_scale_x(speed);
    WrturnChild::at(target).set_scale_y(speed);
    WrturnChild::at(target).set_scale_z(speed);
}

// --- 135b.4 `0x80B27DC0` per-slot angle -> speed factor ----------------------

/// Converts a signed angle into a multiplier around 1.0 using the variant's curve; the sign of the
/// result depends on spin_dir.
///
/// # Original
/// - Ghidra: `FUN_80b27dc0` at `0x80B27DC0` (272 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b27dc0_FUN_80b27dc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the per-slot record; `+0x8AC` the mode word, `+0x8B8` the sign
///   halfword. Both are only read.
/// - `angle`: signed angle in `1/65536` turn units.
/// - `scale`: radius multiplier applied before the curve denominators.
///
/// # Returns
/// The multiplier, in `f1`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be live; no other pointer is dereferenced.
///
/// # Confidence
/// high - the clamp triple, both constant sets, the mode compare and the sign
/// halfword are literal in the raw stream, and the `u32 -> f32` bias is the
/// documented `0x4330000080000000` pair.
pub unsafe fn wrturn_scale_factor_from_angle_80b27dc0(this: usize, angle: i32, scale: f32) -> f32 {
    let wrturn = DaEnWrturn::at(this);
    let mut magnitude = call1(ABS, angle as u32) as i32;
    // observed: `extsh r4,r3` - the absolute value is kept as an `s16`.
    magnitude = (magnitude as i16) as i32;
    if magnitude > 0x4000 {
        // observed: `li 0x10000`, `li 0x8000`, `subf`, `extsh`.
        magnitude = ((0x8000i32 - magnitude) as i16) as i32;
    }

    // observed: `xoris r3,r4,0x8000`, `lis 0x4330`, `stfd`/`lfd`, `fsub` against
    // the `0x4330000080000000` bias at `0x80B32C70`.
    let biased = (0x4330_0000u64 << 32) | ((magnitude as u32 ^ 0x8000_0000) as u64);
    let widened = (f64::from_bits(biased) - read_f64(rel(F64_80B32C70))) as f32;
    let factor = if wrturn.variant() == 1 {
        let curve = (ro_f32(F_0_4) * widened) / ro_f32(F_16380);
        (scale * curve) / ro_f32(F_96)
    } else {
        let curve = (ro_f32(F_0_1) * widened) / ro_f32(F_16380);
        (scale * curve) * ro_f32(F_0_0625)
    };

    let one = ro_f32(F_1_2);
    if wrturn.spin_dir() == 0 {
        one - factor
    } else {
        one + factor
    }
}


/// Registers the Wait and Move states of daEnWrturn_c, each with its state name, parameter block
/// and the shared callback 0x80B289A0.
///
/// # Original
/// - Ghidra: `FUN_80b287e0` at `0x80B287E0` (448 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b287e0_FUN_80b287e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates two `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data and readable parameter blocks/name strings.
///
/// # Confidence
/// high - two distinct `daEnWrturn_c::StateID_*` strings.
pub unsafe fn register_wrturn_states() {
    register_state(
        rel(0x80B7_9920),
        rel(STATE_WAIT_2 as usize),
        rel(STR_DA_EN_WRTURN_C_STATE_ID_WAIT as usize), // StateID_Wait
        rel(0x80B6_DA00),
        rel(0x80B6_D980),
        rel(0x80B2_89A0),
        None,
    );
    register_state(
        rel(0x80B7_9960),
        rel(STATE_MOVE as usize),
        rel(STR_DA_EN_WRTURN_C_STATE_ID_MOVE as usize), // StateID_Move
        rel(0x80B6_DA00),
        rel(0x80B6_D9A4),
        rel(0x80B2_89A0),
        None,
    );
}

/// Allocates and constructs one daEnWrturn_c actor, with its model holders, the rotator and two
/// fixed pools, and returns it or zero.
///
/// # Original
/// - Ghidra: `FUN_80b27290` at `0x80B27290` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b27290_FUN_80b27290.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x8D0` bytes, initialises two holder pairs and two pools, and
/// installs the class vtable.
///
/// # Safety
/// The allocator, the base constructor, both holder initialisers and
/// `0x802DC9A0` must be callable.
///
/// # Confidence
/// high - the size, the two pool descriptors and every store are literal.
pub unsafe fn da_en_wrturn_c_class_init_80b27290() -> usize {
    let actor = call1(F_BASE_NW, 0x8D0) as usize;
    let wrturn = DaEnWrturn::at(actor as usize);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + VPTR, rel(VTABLE_80B6D6E8));
        call1(D_HEAP_ALLOCATOR_CT, wrturn.heap_addr());
        wrturn.set_res_file(0);
        call1(MDL_CT, wrturn.small_mdl_addr());
        platform::write_u32(wrturn.rotator_addr() as usize, VTABLE_80315BF8);
        platform::write_u32(actor + DaEnWrturn::OFFSET_ROTATOR + 4, wrturn.rotator_addr());
        call1(D_HEAP_ALLOCATOR_CT, wrturn.heap_b_addr());
        wrturn.set_unk_5a8(0);
        call1(MDL_CT, wrturn.mdl_second_addr());
        call5(
            CONSTRUCT_ARRAY,
            wrturn.pool_a_addr(),
            rel(FN_80A2FC50) as u32,
            rel(FN_80A00200) as u32,
            0x0C,
            8,
        );
        call5(
            CONSTRUCT_ARRAY,
            wrturn.pool_b_addr(),
            rel(FN_80A2FC50) as u32,
            rel(FN_80A00200) as u32,
            0x0C,
            6,
        );
    }
    actor
}

/// Forwards a draw call through the interface descriptor at offset 0x18 of the first argument.
///
/// # Original
/// - Ghidra: `FUN_80b28ac0` at `0x80B28AC0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b28ac0_FUN_80b28ac0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`, `second`: as [`s_f_state_id_da_en_water_paipo_execute_state`].
///
/// # Side effects
/// Everything `0x802DCBFC` does.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// medium - identical to [`s_f_state_id_da_en_water_paipo_execute_state`].
pub unsafe fn s_f_state_id_da_en_wrturn_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Forwards a pre-draw call through the interface descriptor at offset 0x24 of the first argument.
///
/// # Original
/// - Ghidra: `FUN_80b28af0` at `0x80B28AF0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b28af0_FUN_80b28af0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`, `second`: as [`s_f_state_id_da_en_water_paipo_execute_state`].
///
/// # Side effects
/// Everything `0x802DCBFC` does.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// medium - identical to [`s_f_state_id_da_en_water_paipo_execute_state`].
pub unsafe fn s_f_state_id_da_en_wrturn_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Clears a state record through the state engine and frees it when mode is positive; returns the
/// record.
///
/// # Original
/// - Ghidra: `FUN_80b289a0` at `0x80B289A0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b289a0_FUN_80b289a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `record`: the state record, possibly null.
/// - `mode`: positive values also free the record.
///
/// # Returns
/// `record`, unchanged.
///
/// # Side effects
/// Clears the record through `0x8015F800(record, 0)` and, when `mode > 0`,
/// frees it through `0x802B9280`.
///
/// # Safety
/// `record`, when non-zero, must be a live state record.
///
/// # Confidence
/// high - the null guard, the sign test and the two calls are literal.
pub unsafe fn s_f_state_virtual_id_da_en_wrturn_destruct(record: u32, mode: i32) -> u32 {
    if record != 0 {
        call2(S_STATE_ID_DT, record, 0);
        if mode > 0 {
            call1(DL, record);
        }
    }
    record
}

/// Destroys the actor's pools, models and heaps, then the base object, and frees the storage when
/// the deleting flag is positive.
///
/// # Original
/// - Ghidra: `FUN_80b28710` at `0x80B28710` (208 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80b28710_FUN_80b28710.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x584` is the registered sub-object with the members
///   at `+0x5F8` and `+0x658`.
/// - `flag`: the deleting flag; only `flag > 0` frees the storage.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Registers the `0x80A00200` thunk on both members (payloads `0x0C` with counts
/// `8` and `6`), releases the four holders, then the base object and optionally
/// the storage.
///
/// # Safety
/// A non-null `this` must be a live instance; the `addic.`/`beq` guard is the
/// inlined `if (&member)` and is never false at run time.
///
/// # Confidence
/// high - both registrations, the swapped counts, the four releases and the
/// flag test are literal; `0x80A00200` is passed as a pointer, never called.
pub unsafe fn da_en_wrturn_destruct(this: usize, flag: i32) -> usize {
    let wrturn = DaEnWrturn::at(this);
    if this == 0 {
        return this;
    }

    // observed: `addic. r30,r3,0x584` / `beq`.
    if wrturn.rotator_addr() as usize != 0 {
        let _ = call4(
            DESTROY_ARR,
            wrturn.pool_b_addr(),
            rel(THUNK_80A00200),
            0x0C,
            6,
        );
        let _ = call4(
            DESTROY_ARR,
            wrturn.pool_a_addr(),
            rel(THUNK_80A00200),
            0x0C,
            8,
        );
        let _ = call2(MDL_DT, wrturn.mdl_second_addr(), 0xFFFF_FFFF);
        let _ = call2(D_HEAP_ALLOCATOR_DT, wrturn.heap_b_addr(), 0xFFFF_FFFF);
    }
    let _ = call2(MDL_DT, wrturn.small_mdl_addr(), 0xFFFF_FFFF);
    let _ = call2(D_HEAP_ALLOCATOR_DT, wrturn.heap_addr(), 0xFFFF_FFFF);
    let _ = call2(D_EN_DT, this as u32, 0);
    if flag > 0 {
        let _ = call1(F_BASE_DL, this as u32);
    }
    this
}

/// Records one player's position offset from this actor and marks the player as present in the
/// slot.
///
/// # Original
/// - Ghidra: `FUN_80b27980` at `0x80B27980` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b27980_FUN_80b27980.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x744`/`+0x754`/`+0x764` are three `f32` per-player
///   arrays, `+0x8C0`/`+0x8C4` two `u8` arrays.
/// - `player`: sign-extended slot index.
///
/// # Side effects
/// Writes the three deltas, the player's `+0x1035` byte and a `1` flag.
///
/// # Safety
/// The player object must be live; an index outside `0..3` writes outside the
/// arrays exactly as the shipped sign-extended index does.
///
/// # Confidence
/// high - the two sign extensions, the `*4` stride, the three subtractions and
/// the two byte stores are literal.
pub unsafe fn wrturn_set_player_ami_roll_and_record_offset_80b27980(this: usize, player: u8) {
    let body = DBaseActor::at(this);
    let index = player as i8;
    let object = call1(DA_PY_MNG_GET_PLAYER, index as i32 as u32) as usize;
    let object_obj = WrturnObject::at(object as usize);
    let object_body = DBaseActor::at(object as usize);
    if call2(D_AC_PY_SET_AMI_ROLL_ACTION, object as u32, body.pos().addr) == 0 {
        return;
    }

    let slot = index as i32 as isize;
    write_f32(
        (this as isize + 0x744 + 4 * slot) as usize,
        object_body.pos().x() - body.pos().x(),
    );
    write_f32(
        (this as isize + 0x754 + 4 * slot) as usize,
        object_body.pos().y() - body.pos().y(),
    );
    write_f32(
        (this as isize + 0x764 + 4 * slot) as usize,
        object_body.pos().z() - body.pos().z(),
    );
    platform::write_u8(
        (this as isize + 0x8C0 + slot) as usize,
        object_obj.unk_1035(),
    );
    platform::write_u8((this as isize + 0x8C4 + slot) as usize, 1);
}
