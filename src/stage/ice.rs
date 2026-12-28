//! `daIce_c`: 85 functions.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DAcPy, DAcPyStageFieldsS, DActor, DActorState, DBaseActor, DBg, DCc, DCcStageFieldsS, DIceEfScale, DaIce, DaIceStageFieldsS, DaPlBase, FBase, MVec3, SCourseLaneMgrS, SIceActorNodeS, SIceChildS, SStageInfoS};
use crate::game::worldmap::*;


/// Plays the magma-wave effect at the actor's position.
///
/// The position is `(+0xAC, +0xB0, 6500.0)`. When the global WorldMap player at
/// `r13-0x54B8` exists and is in mode `(7, 2)`, the effect name is
/// `Wm_en_cmnmagmawave`; otherwise it is `Wm_en_magmawave`. The body clears
/// bit 1 of `+0x620`, submits sound `5`, and posts sound event `0x284`.
///
/// # Original
/// - Ghidra: `FUN_8011F430` at `0x8011F430` (236 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011f430_FUN_8011f430.c`
///
/// # Arguments
/// * `actor` - WorldMap actor playing the effect.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One effect spawn, one state-bit clear, one channel call, and one sound event.
///
/// # Safety
/// `actor` must be live; the SDA player pointer and sound manager must be
/// readable.
///
/// # Confidence
/// high - both mode tests, the branch, and all five calls are explicit.
pub unsafe fn wm_magma_wave_effect(actor: usize) {
    let ice = DaIce::at(actor);
    let mut position = crate::platform::GuestLocal::new( [0u8; 12]);
    position[0..4].copy_from_slice(&crate::game::layouts::RecWmMagmaWaveEffectActor::at(actor as usize).pos().to_be_bytes());
    position[4..8].copy_from_slice(&crate::game::layouts::RecWmMagmaWaveEffectActor::at(actor as usize).unk_b0().to_be_bytes());
    position[8..12].copy_from_slice(&platform::read_u32(R2_5AC4_6500).to_be_bytes());
    let player = platform::read_u32(SDA_54B8_OBJECT) as usize;
    let special = player != 0
        && SStageInfoS::at(player as usize).stage_id() == 7
        && SStageInfoS::at(player as usize).area_id() == 2;
    let name = if special {
        WM_NAME_EN_CMNMAGMAWAVE_A
    } else {
        WM_NAME_EN_MAGMAWAVE
    };
    platform::call5(FUN_8016C890, name as u32, 0, position.as_ptr() as u32, 0, 0);
    ice.set_unk_620(ice.unk_620() & 0xFFFF_FFFD);
    platform::call2(FUN_800B8250, (actor + DaIce::OFFSET_UNK_620) as u32, 5);
    let mut record = crate::platform::GuestLocal::new( [0u8; 16]);
    platform::call2(
        FUN_8006A4B0,
        record.as_mut_ptr() as u32,
        (actor + DBaseActor::OFFSET_POS) as u32,
    );
    platform::call4(
        FUN_80198C30,
        platform::read_u32(SDA_5920_WORD),
        0x284,
        record.as_ptr() as u32,
        0,
    );
}

/// Detaches a player's record from the four active player objects.
///
/// # Original
/// - Ghidra: `FUN_8011BDA0` at `0x8011BDA0` (148 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011bda0_FUN_8011bda0.c`
///
/// # Arguments
/// * `record` - record whose `+0x2A78` identity is matched and whose `+0x128`
///   index drives the final cue.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For player slots `0..3`, resolves `0x8005F900(slot)`; when the player exists
/// and `0x80162D00(player + 0x2A78) == record`, calls `0x8012E510(player,
/// record)`. Finally posts cue `0x11` when `*(record + 0x128) >= 0`.
///
/// # Safety
/// `record` must be live and the player manager initialised.
///
/// # Confidence
/// medium - the loop bounds and calls are literal; the "identity" role of
/// `+0x2A78` is inferred from the equality test.
pub unsafe fn da_ice_delete_ready(record: usize) {
    let mut slot: u32 = 0;
    while slot < 4 {
        let player = platform::call1(FUN_8005F900, slot);
        if player != 0 {
            let identity = DAcPy::at(player as usize).unk_2a78();
            if platform::call1(FUN_80162D00, identity) == record as u32 {
                platform::call2(FUN_8012E510, player, record as u32);
            }
        }
        slot += 1;
    }
    if crate::game::layouts::DActor::at(record as usize).unk_128() >= 0 {
        platform::call3(FUN_80065480, record as u32, 0x11, 0xFFFF_FFFF);
    }
}

/// Installs an eight-float vector unless it equals the stored default.
///
/// # Original
/// - Ghidra: `FUN_8011C630` at `0x8011C630` (176 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011c630_FUN_8011c630.c`
///
/// # Arguments
/// * `object` - owner of the vector slot at `+0x620`.
/// * `values` - candidate eight-float vector.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800B80E0(object + 0x620, *(object + 4) & 0xF, values_or_null)`,
/// where the pointer is `0` when all eight floats equal the defaults at
/// `0x80358BA8..0x80358BC4`.
///
/// # Safety
/// `values` must point at eight readable floats and `object` must be live.
///
/// # Confidence
/// high - the eight comparisons and the null substitution are literal.
pub unsafe fn da_ice_init_effect(object: usize, values: usize) {
    let ice_ef_scale = DIceEfScale::at(values);
    let mut is_default = false;
    if ice_ef_scale.unk_0() == read_f32(DEF_VEC_80358BA8)
        && ice_ef_scale.unk_4() == crate::game::layouts::GlbDefVecAt80358ba8::at(DEF_VEC_80358BA8 as usize).unk_4()
        && ice_ef_scale.unk_8() == crate::game::layouts::GlbDefVecAt80358ba8::at(DEF_VEC_80358BA8 as usize).unk_8()
        && ice_ef_scale.unk_c() == crate::game::layouts::GlbDefVecAt80358ba8::at(DEF_VEC_80358BA8 as usize).unk_c()
        && ice_ef_scale.unk_10() == crate::game::layouts::GlbDefVecAt80358ba8::at(DEF_VEC_80358BA8 as usize).unk_10()
        && ice_ef_scale.unk_14() == crate::game::layouts::GlbDefVecAt80358ba8::at(DEF_VEC_80358BA8 as usize).unk_14()
        && ice_ef_scale.unk_18() == crate::game::layouts::GlbDefVecAt80358ba8::at(DEF_VEC_80358BA8 as usize).unk_18()
        && ice_ef_scale.unk_1c() == crate::game::layouts::GlbDefVecAt80358ba8::at(DEF_VEC_80358BA8 as usize).unk_1c()
    {
        is_default = true;
    }
    let argument = if is_default { 0 } else { values };
    platform::call3(
        FUN_800B80E0,
        (object + DaIce::OFFSET_UNK_620) as u32,
        FBase::at(object).params() & 0xF,
        argument as u32,
    );
}

/// Forwards a word to the `0x802DCBFC` dispatcher with the descriptor at
/// `value + 0x5EC`'s table row.
///
/// Ghidra prints `FUN_802dcbfc(param_1, 0x802F4CD8)`. The disassembly shows the
/// full shape at `0x8011D6E8..0x8011D700`: `r4 = 0x802F4CD8`,
/// `r0 = *(value + 0x5EC)`, `mulli r0,r0,12`, `add r12,r4,r0`, so the
/// descriptor is `0x802F4CD8 + 12 * *(value + 0x5EC)` and `r4` keeps the table
/// base.
///
/// # Original
/// - Ghidra: `FUN_8011D6E0` at `0x8011D6E0` (56 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011d6e0_FUN_8011d6e0.c`
///
/// # Arguments
/// * `value` - object whose `+0x5EC` word selects the 12-byte record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One dispatched call with `r3 = value` and `r4 = 0x802F4CD8`.
///
/// # Safety
/// `value + 0x5EC` must be readable and the selected record must be live.
///
/// # Confidence
/// high - the index load, the `mulli 12`, the table base and the `bl` are
/// literal.
pub unsafe fn da_ice_enlarge_bgc(value: u32) {
    // observed 0x8011D6F4..0x8011D700: index +0x5EC, table 0x802F4CD8 in r4
    // and r12 = table + 12 * index.
    let _ = interface_call2::<u32>(
        DATA_802F4CD8,
        value,
        DaIce::at(value as usize).unk_5ec().wrapping_mul(12),
        DATA_802F4CD8 as u32,
    );
}

/// Adds the object's three offsets to the shared position at `0x80162590`.
///
/// # Original
/// - Ghidra: `FUN_8011D8C0` at `0x8011D8C0` (104 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011d8c0_FUN_8011d8c0.c`
///
/// # Arguments
/// * `object` - record with offsets at `+0x584..+0x5A4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xAC`, `+0xB0`, `+0xB4` of the object returned by `0x80162590`.
///
/// # Safety
/// `0x80162590` must return a live object.
///
/// # Confidence
/// high - the operand order matches [`da_enemy_ice_update_pos`] and the export exactly.
pub unsafe fn da_ice_enemy_attach(object: usize) {
    let ice = DaIce::at(object);
    let target = crate::platform::call1(FUN_80162590, object as u32) as usize;
    let high = ice.unk_5a4();
    let low = ice.unk_58c();
    let mid_high = ice.unk_5a0();
    let mid_low = ice.unk_588();
    DBaseActor::at(target as usize).pos().set_x(ice.unk_59c() + ice.unk_584());
    DBaseActor::at(target as usize).pos().set_y(mid_high + mid_low);
    DBaseActor::at(target as usize).pos().set_z(high + low);
}

/// Returns the first word of the object at `0x80162590`.
///
/// # Original
/// - Ghidra: `FUN_8011F3F0` at `0x8011F3F0` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011f3f0_FUN_8011f3f0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0` when `0x80162590` returns null, otherwise that object's first word.
///
/// # Side effects
/// None.
///
/// # Safety
/// The getter must be safe to call without arguments.
///
/// # Confidence
/// high - the null check and single load are literal.
pub unsafe fn da_ice_get_parent_id(this: u32) -> u32 {
    // observed: `r3` passes straight through to 0x80162590.
    let object = crate::platform::call1(FUN_80162590, this);
    if object == 0 {
        return 0;
    }
    FBase::at(object as usize).id()
}

/// Submits a queried record with the `2` tag.
///
/// # Original
/// - Ghidra: `FUN_8011F5D0` at `0x8011F5D0` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011f5d0_FUN_8011f5d0.c`
///
/// # Arguments
/// * `object` - record passed to the query and the submitter.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets the local id to `-1`, queries `0x8011EDA0(object, &id)` and, when the
/// query succeeds, calls `0x8011EB00(object, 0x800B2EE0(2), id)`.
///
/// # Safety
/// `object` must be live.
///
/// # Confidence
/// high - both calls, the sentinel and the tag `2` are literal.
pub unsafe fn da_ice_execute_state_freeze(object: usize) {
    let mut id = crate::platform::GuestLocal::new( [0u32; 1]);
    id[0] = 0xFFFF_FFFF;
    if platform::call2(FUN_8011EDA0, object as u32, id.as_mut_ptr() as u32) != 0 {
        let tag = platform::call1(FUN_800B2EE0, 2);
        platform::call3(FUN_8011EB00, object as u32, tag, id[0]);
    }
}

/// Chooses and submits the two or three ground colliders from `+0x5B4`.
///
/// # Original
/// - Ghidra: `FUN_8011D450` at `0x8011D450` (312 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011d450_FUN_8011d450.c`
///
/// # Arguments
/// * `object` - magma-wave object with the height `+0x5B4`, the segment table
///   at `+0x554..+0x584` and the height-field state at `+0x1EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the object's header type is `1`, submits an empty collider set and
/// clears `+0x23C`. Otherwise fills the three descriptors from `+0x5B4` and
/// submits them through `0x8006D090`.
///
/// # Safety
/// `object` must be live and the height-field state must accept the descriptor
/// pointers.
///
/// # Confidence
/// medium - the arithmetic and both calls are literal; the descriptor fields
/// are inferred collider words.
pub unsafe fn da_ice_set_bc(object: usize) {
    let ice = DaIce::at(object);
    let kind = (FBase::at(object).params() >> 16) & 3;
    if kind == 1 {
        platform::call5(FUN_8006D090, (object + DActor::OFFSET_BC) as u32, object as u32, 0, 0, 0);
        ice.set_unk_23c(0);
        return;
    }
    let height = ice.unk_5b4();
    ice.set_unk_560(0);
    let half = read_f32(R2_5B5C_HALF) * height;
    let span = read_f32(R2_5B0C_4096);
    let low = span * (half - read_f32(R2_5B08_THREE));
    ice.set_unk_554(1);
    ice.set_unk_564(1);
    ice.set_unk_574(1);
    let low_i = low as i32;
    ice.set_unk_558(-low_i);
    ice.set_unk_55c(low_i);
    ice.set_unk_578(0x4000);
    ice.set_unk_568(-low_i);
    ice.set_unk_56c(low_i);
    ice.set_unk_570((span * ice.unk_5b8()) as i32);
    ice.set_unk_57c((span * (ice.unk_5b8() - read_f32(R2_5B28_FOUR))) as i32);
    ice.set_unk_580((span * (half - read_f32(R2_5B5C_HALF))) as i32);
    platform::call5(
        FUN_8006D090,
        (object + DActor::OFFSET_BC) as u32,
        object as u32,
        (object + DaIce::OFFSET_UNK_554) as u32,
        (object + DaIce::OFFSET_UNK_564) as u32,
        (object + DaIce::OFFSET_UNK_574) as u32,
    );
}

/// Builds the tall/short collider pair used while the object is above ground.
///
/// # Original
/// - Ghidra: `FUN_8011D590` at `0x8011D590` (336 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011d590_FUN_8011d590.c`
///
/// # Arguments
/// * `object` - magma-wave object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the player slot byte at `+0x38D`, fills the descriptor words at
/// `+0x554..+0x584` and submits them through `0x8006D090`. For a header type of
/// `1` it submits the empty set instead and clears `+0x23C`.
///
/// # Safety
/// `object` must be live and the height-field state must accept the descriptor
/// pointers.
///
/// # Confidence
/// medium - constants and calls are literal; the descriptor roles are inferred.
pub unsafe fn da_ice_set_carry_bc(object: usize) {
    let ice = DaIce::at(object);
    let kind = (FBase::at(object).params() >> 16) & 3;
    if kind == 1 {
        platform::call5(FUN_8006D090, (object + DActor::OFFSET_BC) as u32, object as u32, 0, 0, 0);
        ice.set_unk_23c(0);
        return;
    }
    platform::call1(
        FUN_8005F900,
        (crate::game::layouts::RecDaIceSetCarryBcObject::at(object as usize).owner_player() as i8) as u32,
    );
    let threshold = read_f32(R2_5B00_26);
    let height = read_f32(R2_5B5C_HALF) * ice.unk_5b4();
    let span = read_f32(R2_5B0C_4096);
    let low_i = (span * (height - read_f32(R2_5B4C_EIGHT))) as i32;
    ice.set_unk_560(0);
    ice.set_unk_554(1);
    ice.set_unk_564(1);
    ice.set_unk_558(-low_i);
    ice.set_unk_55c(low_i);
    crate::game::layouts::RecDaIceSetCarryBcObject::at(object as usize).set_unk_568( 0xFFFF_E000);
    crate::game::layouts::RecDaIceSetCarryBcObject::at(object as usize).set_unk_56c( 0x2000);
    ice.set_unk_570((span * (read_f32(R2_5B68_ONE) + ice.unk_5b8())) as i32);
    ice.set_unk_574(1);
    ice.set_unk_578(0x6000);
    ice.set_unk_57c((span * (ice.unk_5b8() - read_f32(R2_5B04_SIX))) as i32);
    if ice.unk_5b4() >= threshold {
        ice.set_unk_580((span * height) as i32);
    } else {
        crate::game::layouts::RecDaIceSetCarryBcObject::at(object as usize).set_unk_580( 0x2000);
    }
    platform::call5(
        FUN_8006D090,
        (object + DActor::OFFSET_BC) as u32,
        object as u32,
        (object + DaIce::OFFSET_UNK_554) as u32,
        (object + DaIce::OFFSET_UNK_564) as u32,
        (object + DaIce::OFFSET_UNK_574) as u32,
    );
}

/// Chooses the push response for a player touching the object.
///
/// # Original
/// - Ghidra: `FUN_8011DBB0` at `0x8011DBB0` (292 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011dbb0_FUN_8011dbb0.c`
///
/// # Arguments
/// * `object` - magma-wave object; the response word is `+0x5C0`.
/// * `other` - contacting actor; the kind byte is `+0x38C`, the height `+0xEC`.
///
/// # Returns
/// `1` when a response was selected, `0` for every other kind.
///
/// # Side effects
/// Writes `+0x5C0` of `object` on success.
///
/// # Safety
/// Both pointers must be live.
///
/// # Confidence
/// medium - the branch tree is literal; "player kind" and "height" are inferred
/// from the sibling contact handlers.
pub unsafe fn da_ice_check_push_sink(object: usize, other: usize) -> u32 {
    let base_actor = DBaseActor::at(other);
    let ice = DaIce::at(object);
    let kind = DActor::at(other).kind();
    if kind == 1 {
        if platform::call1(FUN_80056BD0, other as u32) == 0 {
            if platform::call2(FUN_80056CF0, other as u32, 0x1C) != 0
                || platform::call2(FUN_80056CF0, other as u32, 0x1F) != 0
            {
                ice.set_unk_5c0(1);
                return 1;
            }
            if base_actor.speed().y() < read_f32(0x8042_D5A4) {
                ice.set_unk_5c0(0);
                return 1;
            }
        } else if platform::call2(FUN_80056CF0, other as u32, 0x1C) != 0 {
            ice.set_unk_5c0(1);
            return 1;
        }
    } else if kind == 2 {
        if platform::call2(FUN_80056CF0, other as u32, 0x1C) != 0 {
            ice.set_unk_5c0(1);
            return 1;
        }
        if base_actor.speed().y() < read_f32(0x8042_D5A4) {
            ice.set_unk_5c0(0);
            return 1;
        }
    }
    0
}

/// Returns the object's child record pointer.
///
/// # Original
/// - Ghidra: `FUN_8011DCE0` at `0x8011DCE0` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011dce0_FUN_8011dce0.c`
///
/// # Arguments
/// * `object` - magma-wave object.
///
/// # Returns
/// The word at `+0x61C`, the small per-contact record.
///
/// # Side effects
/// None.
///
/// # Safety
/// `object + 0x61C` must be readable.
///
/// # Confidence
/// high - one load.
pub unsafe fn da_ice_get_manager(object: usize) -> u32 {
    DaIce::at(object).unk_61c()
}

/// Returns zero; placeholder used by the contact dispatchers.
///
/// # Original
/// - Ghidra: `FUN_8011DE40` at `0x8011DE40` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011de40_FUN_8011de40.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None.
///
/// # Confidence
/// high - literal `return 0`.
pub unsafe fn da_ice_check_upper_break() -> u32 {
    0
}

/// Tests two names and forwards contact event `0x11` when one is absent.
///
/// # Original
/// - Ghidra: `FUN_8011DCF0` at `0x8011DCF0` (336 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011dcf0_FUN_8011dcf0.c`
///
/// # Arguments
/// * `object` - magma-wave object; the name component is at `+0x394`.
/// * `other` - contacting actor; the kind byte is `+0x38C`.
///
/// # Returns
/// `0` when both `0x803758B8` and `0x80375878` are absent, when the actor is
/// not kind `1`/`2`; `1` after the event is posted.
///
/// # Side effects
/// May post a positionless sound through `0x800D8B00` for name ids below `4`,
/// then calls the actor's `+0x60` slot `0x3F4` with `(object, 0x11)`.
///
/// # Safety
/// Both objects and their vtables must be readable.
///
/// # Confidence
/// medium - the query chain, sound call and event id are literal; the kind byte
/// role is inferred from the sibling handlers.
pub unsafe fn da_ice_check_under_break(object: usize, other: usize) -> u32 {
    let base = object + DActorState::OFFSET_STATE_MGR;
    let component = vcall0(base, 0x28) as usize;
    if vcall1(component, 0x14, DATA_803758B8 as u32) == 0 {
        let component = vcall0(base, 0x28) as usize;
        if vcall1(component, 0x14, DATA_80375878 as u32) == 0 {
            return 0;
        }
    }
    let kind = DActor::at(other).kind();
    if kind != 1 && kind != 2 {
        return 0;
    }
    let name = vcall60_0(other, 0x6C) as usize;
    let name_id = platform::read_u8(name);
    if name_id < 4 {
        let sound = platform::read_u32(SDA_5678_SOUND);
        let id = platform::read_u8(vcall60_0(other, 0x6C) as usize);
        platform::call6(FUN_800D8B00, sound, id as i8 as i32 as u32, 6, 2, 0, 0);
    }
    vcall60_2(other, 0x3F4, object as u32, 0x11);
    1
}

/// Runs one name test and, when it matches, forwards a contact event.
///
/// # Original
/// - Ghidra: `FUN_8011DE50` at `0x8011DE50` (172 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011de50_FUN_8011de50.c`
///
/// # Arguments
/// * `object` - magma-wave object; the name component is at `+0x394`.
/// * `other` - contacting actor; the kind byte is `+0x38C`.
///
/// # Returns
/// `1` when the `0x803759F8` name is present and the actor is kind `1`/`2`,
/// otherwise `0`.
///
/// # Side effects
/// Calls the actor's `+0x60` slot `0x3F4` with `(object, 3)`.
///
/// # Safety
/// Both objects and their vtables must be readable.
///
/// # Confidence
/// medium - the query and the call are literal; the event `3` is inferred.
pub unsafe fn da_ice_check_side_break(object: usize, other: usize) -> u32 {
    let base = object + DActorState::OFFSET_STATE_MGR;
    let component = vcall0(base, 0x28) as usize;
    let query = vcall1(component, 0x14, DATA_803759F8 as u32);
    let kind = DActor::at(other).kind();
    // observed: `(int)(-query | query) < 0` is true exactly when query != 0.
    if query != 0 && (kind == 1 || kind == 2) {
        vcall60_2(other, 0x3F4, object as u32, 3);
        1
    } else {
        0
    }
}

/// Probes the ground under the object and sets the contact sound flag.
///
/// # Original
/// - Ghidra: `FUN_8011DF00` at `0x8011DF00` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011df00_FUN_8011df00.c`
///
/// # Arguments
/// * `object` - magma-wave object; `+0x5B8` is the probe offset and `+0x38F`
///   the player slot used by the probe.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears bit 1 of `+0x620`, then submits mode `7` when the probe returns `1`
/// or submits mode `2` and commits the descriptor otherwise.
///
/// # Safety
/// `object` must be live and `0x80075270` must accept the position pair.
///
/// # Confidence
/// medium - calls and stores are literal; the sound modes are inferred.
pub unsafe fn da_ice_break_effect(object: usize) {
    let base_actor = DBaseActor::at(object);
    let ice = DaIce::at(object);
    let probe = call_f64_f64_u32_u32_ret(
        FUN_80075270,
        base_actor.pos().x() as f64,
        (base_actor.pos().y() + read_f32(R2_5AD8_0_7) * ice.unk_5b8()) as f64,
        DActor::at(object).layer() as u32,
        0,
    );
    ice.set_unk_620(ice.unk_620() & 0xFFFF_FFFD);
    if probe == 1 {
        platform::call2(FUN_800B8250, (object + DaIce::OFFSET_UNK_620) as u32, 7);
    } else {
        platform::call2(FUN_800B8250, (object + DaIce::OFFSET_UNK_620) as u32, 2);
        platform::call1(FUN_800B82D0, (object + DaIce::OFFSET_UNK_620) as u32);
    }
}

/// Second ground-probe variant with mode `3` on the fallback branch.
///
/// # Original
/// - Ghidra: `FUN_8011DF90` at `0x8011DF90` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011df90_FUN_8011df90.c`
///
/// # Arguments
/// * `object` - magma-wave object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same as [`da_ice_break_effect`], except the fallback submits mode `3`.
///
/// # Safety
/// `object` must be live and `0x80075270` must accept the position pair.
///
/// # Confidence
/// medium - identical structure to [`da_ice_break_effect`]; only the mode differs.
pub unsafe fn da_ice_melt_effect(object: usize) {
    let probe = call_f64_f64_u32_u32_ret(
        FUN_80075270,
        crate::game::layouts::DBaseActor::at(object as usize).pos().x() as f64,
        (crate::game::layouts::DBaseActor::at(object as usize).pos().y() + read_f32(R2_5AD8_0_7) * crate::game::layouts::DaIce::at(object as usize).unk_5b8()) as f64,
        crate::game::layouts::DActor::at(object as usize).layer() as u32,
        0,
    );
    crate::game::layouts::DaIce::at(object as usize).set_unk_620(crate::game::layouts::DaIce::at(object as usize).unk_620() & 0xFFFF_FFFD);
    if probe == 1 {
        platform::call2(FUN_800B8250, (object + DaIce::OFFSET_UNK_620) as u32, 7);
    } else {
        platform::call2(FUN_800B8250, (object + DaIce::OFFSET_UNK_620) as u32, 3);
        platform::call1(FUN_800B82D0, (object + DaIce::OFFSET_UNK_620) as u32);
    }
}

/// Dispatches the first contact response.
///
/// # Original
/// - Ghidra: `FUN_8011E020` at `0x8011E020` (380 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011e020_FUN_8011e020.c`
///
/// # Arguments
/// * `object` - magma-wave object; `+0x60C` and `+0x61C` gate the response,
///   `+0x538` holds the contact flags.
/// * `other` - contacting actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call `0x8011D380(object, side, other)` or the shared submitter
/// `0x8011EB00` with a name id from slot `0x6C`.
///
/// # Safety
/// Both objects and all three vtables must be readable.
///
/// # Confidence
/// medium - the gates and calls are literal; the child-record role is inferred.
pub unsafe fn da_ice_call_back_head(object: usize, other: usize) {
    let da_ice_check_under_break =
        crate::platform::guest_fn!(0x8011_DCF0usize, fn(usize, usize) -> u32);
    let ice = DaIce::at(object);
    let mut disabled = true;
    if ice.unk_60c() == 0 {
        let child = ice.unk_61c() as usize;
        let mut child_ready = false;
        if child != 0 && SIceChildS::at(child as usize).ready_18() != 0 {
            child_ready = true;
        }
        if !child_ready {
            disabled = false;
        }
    }
    if disabled {
        return;
    }
    if (ice.unk_538() & 0xE) == 0 && da_ice_check_under_break(object, other) == 0 {
        return;
    }
    // observed: `fcmpo` + `cror 2,1,2` + `mfcr`/`rlwinm`/`cntlzw` answers 1
    // for `object + 0xAC < other + 0xAC` **and for unordered**; `>` alone
    // would answer 0 for NaN (wave 227).
    let side = (!(DBaseActor::at(object).pos().x() >= DBaseActor::at(other).pos().x())) as u32;
    let kind = DActor::at(other).kind();
    if (kind == 1 || kind == 2) && vcall60_0(other, 0x3D4) != 0 {
        platform::call3(FUN_8011D380, object as u32, side, other as u32);
        return;
    }
    let other_name = vcall60_0(other, 0x6C) as usize;
    // observed 0x8011E3A4 `extsb r0,r0` before the -1 test and 0x8011E3D0/0x8011E400
    // `extsb r5,r0` before 0x8011EB00; the name is a signed byte.
    let source = if platform::read_u8(other_name) == 0xff {
        object
    } else {
        other
    };
    let name = platform::read_u8(vcall60_0(source, 0x6C) as usize) as i8 as i32 as u32;
    platform::call3(FUN_8011EB00, object as u32, side, name);
}

/// Dispatches the second contact response with the `+0x608` bit-0 gate.
///
/// # Original
/// - Ghidra: `FUN_8011E1A0` at `0x8011E1A0` (640 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011e1a0_FUN_8011e1a0.c`
///
/// # Arguments
/// * `object` - magma-wave object.
/// * `other` - contacting actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// With bit 0 of `+0x608` clear, tests four names in order and, when any is
/// present, calls `0x8011DBB0` and re-tags the component with `0x803756F8`.
/// With the bit set, runs the contact gate and calls `0x8011D2B0` or the shared
/// submitter.
///
/// # Safety
/// Both objects and their vtables must be readable.
///
/// # Confidence
/// medium - every branch and call is literal; the event ids are inferred.
pub unsafe fn da_ice_call_back_foot(object: usize, other: usize) {
    let ice = DaIce::at(object);
    let mut disabled = true;
    if ice.unk_60c() == 0 {
        let child = ice.unk_61c() as usize;
        let mut child_ready = false;
        if child != 0 && SIceChildS::at(child as usize).ready_18() != 0 {
            child_ready = true;
        }
        if !child_ready {
            disabled = false;
        }
    }
    if disabled {
        return;
    }
    let base = object + DActorState::OFFSET_STATE_MGR;
    if (ice.unk_608() & 1) == 0 {
        // observed: the original returns only when all four name queries answer
        // zero; one present name is enough to run the contact test.
        let mut any_present = false;
        for name in [DATA_80375738, DATA_803757B8, DATA_80375778, DATA_803756F8] {
            let component = vcall0(base, 0x28) as usize;
            if vcall1(component, 0x14, name as u32) != 0 {
                any_present = true;
                break;
            }
        }
        if !any_present {
            return;
        }
        if platform::call2(0x8011_DBB0, object as u32, other as u32) != 0 {
            vcall1(base, 0x18, DATA_803756F8 as u32);
        }
        return;
    }
    if (ice.unk_538() & 0xE) == 0 && platform::call2(0x8011_DE40, object as u32, other as u32) == 0
    {
        return;
    }
    // observed: `fcmpo` + `cror 2,1,2` + `mfcr`/`rlwinm`/`cntlzw` answers 1
    // for `object + 0xAC < other + 0xAC` **and for unordered**; `>` alone
    // would answer 0 for NaN (wave 227).
    let side = (!(DBaseActor::at(object).pos().x() >= DBaseActor::at(other).pos().x())) as u32;
    let kind = DActor::at(other).kind();
    if kind == 1 || kind == 2 {
        platform::call3(FUN_8011D2B0, object as u32, side, other as u32);
        return;
    }
    let other_name = vcall60_0(other, 0x6C) as usize;
    let source = if platform::read_u8(other_name) == 0xff {
        object
    } else {
        other
    };
    let name = platform::read_u8(vcall60_0(source, 0x6C) as usize) as i8 as i32 as u32;
    // observed 0x8011E3D0/0x8011E400 `extsb r5,r0` before 0x8011EB00.
    platform::call3(FUN_8011EB00, object as u32, side, name);
}

/// Dispatches the third contact response, branching on actor kinds `1` and `2`.
///
/// # Original
/// - Ghidra: `FUN_8011E420` at `0x8011E420` (600 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011e420_FUN_8011e420.c`
///
/// # Arguments
/// * `object` - magma-wave object.
/// * `other` - contacting actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For kind `1`, tests the `0x3D4` slot and `0x80056CF0(other, 0x3C)`, then
/// calls `0x8011D380`, `0x8011D1E0` or the shared submitter. Kind `2` skips the
/// `0x3C` test; every other kind uses the `-1` name-id fallback.
///
/// # Safety
/// Both objects and their vtables must be readable.
///
/// # Confidence
/// medium - the branch tree is literal; the `0x3C` test is an inferred state.
pub unsafe fn da_ice_call_back_wall(object: usize, other: usize) {
    let ice = DaIce::at(object);
    let mut disabled = true;
    if ice.unk_60c() == 0 {
        let child = ice.unk_61c() as usize;
        let mut child_ready = false;
        if child != 0 && SIceChildS::at(child as usize).ready_18() != 0 {
            child_ready = true;
        }
        if !child_ready {
            disabled = false;
        }
    }
    if disabled {
        return;
    }
    // observed: `fcmpo` + `cror 2,1,2` + `mfcr`/`rlwinm`/`cntlzw` answers 1
    // for `object + 0xAC < other + 0xAC` **and for unordered**; `>` alone
    // would answer 0 for NaN (wave 227).
    let side = (!(DBaseActor::at(object).pos().x() >= DBaseActor::at(other).pos().x())) as u32;
    let kind = DActor::at(other).kind();
    let gate = (ice.unk_538() & 0xE) != 0
        || crate::platform::in_frame(0x8011_DE50, || da_ice_check_side_break(object, other)) != 0;
    if kind == 1 {
        if !gate {
            return;
        }
        if vcall60_0(other, 0x3D4) != 0 {
            platform::call3(FUN_8011D380, object as u32, side, other as u32);
        } else if platform::call2(FUN_80056CF0, other as u32, 0x3C) == 0 {
            let own_name = vcall60_0(object, 0x6C) as usize;
            // observed 0x8011E554 `extsb r5,r0` before 0x8011EB00.
            let name = platform::read_u8(own_name) as i8 as i32 as u32;
            platform::call3(FUN_8011EB00, object as u32, side, name);
        } else {
            platform::call3(FUN_8011D1E0, object as u32, side, other as u32);
        }
    } else if kind == 2 {
        if !gate {
            return;
        }
        if vcall60_0(other, 0x3D4) != 0 {
            platform::call3(FUN_8011D380, object as u32, side, other as u32);
        } else {
            let own_name = vcall60_0(object, 0x6C) as usize;
            // observed 0x8011E5D0 `extsb r5,r0` before 0x8011EB00.
            let name = platform::read_u8(own_name) as i8 as i32 as u32;
            platform::call3(FUN_8011EB00, object as u32, side, name);
        }
    } else {
        if !gate {
            return;
        }
        let other_name = vcall60_0(other, 0x6C) as usize;
        if platform::read_u8(other_name) == 0xFF {
            let own_name = vcall60_0(object, 0x6C) as usize;
            // observed 0x8011E640 `extsb r5,r0` before 0x8011EB00.
            let name = platform::read_u8(own_name) as i8 as i32 as u32;
            platform::call3(FUN_8011EB00, object as u32, side, name);
        } else {
            platform::call3(FUN_8011D100, object as u32, side, other as u32);
        }
    }
}

/// Commits one contact response into the player and the child record.
///
/// # Original
/// - Ghidra: `FUN_8011EB00` at `0x8011EB00` (176 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011eb00_FUN_8011eb00.c`
///
/// # Arguments
/// * `object` - magma-wave object; the child record is `+0x61C`.
/// * `flag` - byte copied to the player's `+0x459`.
/// * `id` - name/voice id (`0..3` posts a positional sound).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the player's `+0x459`/`+0x38D`, sets the child's `+0x18` to `1`,
/// optionally posts a sound through `0x800E20A0`, calls `0x80065480` with
/// `(0x11, -1)`, refreshes `+0x460`, and sets the object's `+0x60C` to `1`.
///
/// # Safety
/// `object` must be live and `0x80162590` must return a live player.
///
/// # Confidence
/// medium - the stores and calls are literal; the player field roles are
/// inferred from the sibling handlers.
pub unsafe fn da_ice_break_req(object: usize, flag: u8, id: u32) {
    let ice = DaIce::at(object);
    let player = crate::platform::call1(FUN_80162590, object as u32) as usize;
    DAcPyStageFieldsS::at(player).set_unk_459(flag);
    crate::game::layouts::RecDaIceBreakReqPlayer::at(player as usize).set_owner_player( id as u8);
    let child = ice.unk_61c() as usize;
    SIceChildS::at(child as usize).set_ready_18(1);
    if id < 4 {
        let channel = platform::call1(FUN_8009F6D0, (player + 0x510) as u32);
        call_f64_f64_u32_u32_u32_u32(
            FUN_800E20A0,
            read_f32(R2_63F8_ZERO) as f64,
            read_f32(R2_63F4_24) as f64,
            platform::read_u32(SDA_5630_SOUND_BANK),
            object as u32,
            channel,
            id,
        );
    }
    platform::call3(FUN_80065480, object as u32, 0x11, 0xFFFF_FFFF);
    platform::call1(FUN_8007F950, (object + DaIce::OFFSET_UNK_460) as u32);
    crate::game::layouts::RecDaIceBreakReqPlayer::at(player as usize).set_owner_player( id as u8);
    ice.set_unk_60c(1);
}

/// Copies the child's stored name id and switches it to state `3`.
///
/// # Original
/// - Ghidra: `FUN_8011EBB0` at `0x8011EBB0` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011ebb0_FUN_8011ebb0.c`
///
/// # Arguments
/// * `object` - magma-wave object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the player's `+0x38D`, then the child's `+0x18 = 3`, then the
/// object's `+0x60C = 1`.
///
/// # Safety
/// `object` must be live and `0x80162590` must return a live player.
///
/// # Confidence
/// medium - the two `+0x61C` lookups and all stores are literal.
pub unsafe fn da_ice_floatbreak_req(object: usize) {
    let player = crate::platform::call1(FUN_80162590, object as u32) as usize;
    let child = platform::call1(FUN_8011DCE0, object as u32) as usize;
    crate::game::layouts::RecDaIceFloatbreakReqPlayer::at(player as usize).set_owner_player( SIceChildS::at(child as usize).tag_30() as u8);
    let child_again = platform::call1(FUN_8011DCE0, object as u32) as usize;
    SIceChildS::at(child_again as usize).set_ready_18(3);
    DaIce::at(object).set_unk_60c(1);
}

/// Tries the three contact scans in order.
///
/// # Original
/// - Ghidra: `FUN_8011EDA0` at `0x8011EDA0` (220 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011eda0_FUN_8011eda0.c`
///
/// # Arguments
/// * `object` - magma-wave object.
/// * `mode` - selector forwarded to `0x8011EEF0`.
///
/// # Returns
/// `1` when a scan reports a contact, otherwise `0`. The `0x8011EFE0` scans
/// additionally require the reported id to be `2`.
///
/// # Side effects
/// Calls the three scanners with a shared id word.
///
/// # Safety
/// `object` must be live; the scanners must accept the flag/id pointers.
///
/// # Confidence
/// medium - the nested failure order is literal; the reported id is inferred to
/// be a contact/attack kind.
pub unsafe fn da_ice_check_pl_hasami(object: usize, mode: u32) -> u32 {
    let mut id = crate::platform::GuestLocal::<u32>::new( 0);
    let mut ok = platform::call3(
        FUN_8011EEF0,
        object as u32,
        ((id.as_mut_ptr() as *mut u32)) as u32,
        mode,
    );
    if ok == 0 || *id == 0 {
        ok = platform::call2(
            FUN_8011EE80,
            object as u32,
            ((id.as_mut_ptr() as *mut u32)) as u32,
        );
        if ok == 0 || *id == 0 {
            ok = platform::call3(
                FUN_8011EFE0,
                object as u32,
                0,
                ((id.as_mut_ptr() as *mut u32)) as u32,
            );
            if ok == 0 || *id != 2 {
                ok = platform::call3(
                    FUN_8011EFE0,
                    object as u32,
                    1,
                    ((id.as_mut_ptr() as *mut u32)) as u32,
                );
                if ok != 0 && *id == 2 {
                    return 1;
                }
                return 0;
            }
            return 1;
        }
        return 1;
    }
    1
}

/// Scans the `+0x46C` list for a live contacting actor.
///
/// # Original
/// - Ghidra: `FUN_8011EE80` at `0x8011EE80` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011ee80_FUN_8011ee80.c`
///
/// # Arguments
/// * `object` - object whose list head is `+0x46C`.
/// * `out` - optional word; set to `1` when the actor's `+0x10D4` has bit 1.
///
/// # Returns
/// `1` when at least one list actor is kind `1` or `2`, otherwise `0`.
///
/// # Side effects
/// Clears `*out` first and may set it to `1`.
///
/// # Safety
/// `out` must be null or writable; each list node must be readable.
///
/// # Confidence
/// medium - the list walk and mask are literal; the "attacking" bit is inferred.
pub unsafe fn da_ice_check_pl_attach_head(object: usize, out: u32) -> u32 {
    if out != 0 {
        platform::write_u32(out as usize, 0);
    }
    let mut result = 0u32;
    let mut node = DaIce::at(object).unk_46c() as usize;
    while node != 0 {
        let actor = SIceActorNodeS::at(node as usize).actor() as usize;
        if actor != 0 {
            let kind = DActor::at(actor as usize).kind();
            if kind == 1 || kind == 2 {
                if out != 0 && (DaIce::at(actor as usize).unk_10d4() & 2) != 0 {
                    platform::write_u32(out as usize, 1);
                }
                result = 1;
            }
        }
        node = SIceActorNodeS::at(node as usize).unk_6c() as usize;
    }
    result
}

/// Scans the `+0x470` list and returns the first actor's name id.
///
/// # Original
/// - Ghidra: `FUN_8011EEF0` at `0x8011EEF0` (228 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011eef0_FUN_8011eef0.c`
///
/// # Arguments
/// * `object` - object whose list head is `+0x470`.
/// * `out` - optional word; set to `1` when the actor's `+0x10D4` has bit 0.
/// * `id_out` - optional word; receives the actor name id, `-1` when absent.
///
/// # Returns
/// `1` when at least one list actor is kind `1` or `2`, otherwise `0`.
///
/// # Side effects
/// Clears both output words first and writes them during the walk.
///
/// # Safety
/// Both outputs must be null or writable; each node must be readable.
///
/// # Confidence
/// medium - the walk is literal; the `+0x10D4` bit and name id roles are
/// inferred.
pub unsafe fn da_ice_check_pl_attach_foot(object: usize, out: u32, id_out: u32) -> u32 {
    if out != 0 {
        platform::write_u32(out as usize, 0);
    }
    if id_out != 0 {
        platform::write_u32(id_out as usize, 0xFFFF_FFFF);
    }
    let mut result = 0u32;
    let mut node = DaIce::at(object).unk_470() as usize;
    while node != 0 {
        let actor = SIceActorNodeS::at(node as usize).actor() as usize;
        if actor != 0 {
            let kind = DActor::at(actor as usize).kind();
            if kind == 1 || kind == 2 {
                if out != 0 && (DaIce::at(actor as usize).unk_10d4() & 1) != 0 {
                    platform::write_u32(out as usize, 1);
                }
                if id_out != 0 {
                    let name = vcall60_0(actor, 0x6C) as usize;
                    platform::write_u32(
                        id_out as usize,
                        (platform::read_u8(name) as i8) as i32 as u32,
                    );
                }
                result = 1;
            }
        }
        node = SIceActorNodeS::at(node as usize).unk_70() as usize;
    }
    result
}

/// Scans the `+0x474` collider list with the height-side attack test.
///
/// # Original
/// - Ghidra: `FUN_8011EFE0` at `0x8011EFE0` (324 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011efe0_FUN_8011efe0.c`
/// - Removed: the `0x802DCD6C`/`0x802DCDB8` prologue and epilogue pair
///   (`_savegpr_25`/`_restgpr_25`); the incoming `r3` is the owner object and
///   `r4` the selector the export printed as the helper's "return". `r3` is
///   set explicitly to `result` before the epilogue `bl`.
///
/// # Arguments
/// * `owner` - owner object; the list head is `+0x474` (incoming `r3`).
/// * `mode` - `0` selects actors above the owner, other values below (`r4`).
/// * `out` - optional word set to `1` for a contact and `2` for a hit (`r5`).
///
/// # Returns
/// `1` when the scan found a contact, otherwise `0`. Ghidra prints `void`, but
/// both callers consume the `r3` value left before the epilogue.
///
/// # Side effects
/// Writes `*out` and calls `0x8011F130` for qualifying actors.
///
/// # Safety
/// `out` must be null or writable; the owner and list must be valid.
///
/// # Confidence
/// medium - the list walk, masks, call and register roles are literal; the
/// return value is recovered from the callers because the export says `void`.
pub unsafe fn da_ice_check_pl_attach_wall(owner: usize, mode: u32, out: u32) -> u32 {
    let base_actor = DBaseActor::at(owner);
    let selector = mode;
    if out != 0 {
        platform::write_u32(out as usize, 0);
    }
    let mut result = 0u32;
    let mut node = DaIce::at(owner).unk_474() as usize;
    while node != 0 {
        let actor = SIceActorNodeS::at(node as usize).actor() as usize;
        if actor != 0 {
            let kind = DActor::at(actor as usize).kind();
            if kind == 1 || kind == 2 {
                if selector == 0 {
                    if base_actor.pos().x() <= DBaseActor::at(actor as usize).pos().x() {
                        if out != 0 {
                            let flags = DaIce::at(actor as usize).unk_10d4();
                            if (flags & 0x40) != 0 || (flags & 0x100000) != 0 {
                                platform::write_u32(out as usize, 1);
                                if platform::call3(FUN_8011F130, owner as u32, actor as u32, 0)
                                    != 0
                                {
                                    platform::write_u32(out as usize, 2);
                                }
                            }
                        }
                        result = 1;
                    }
                } else if DBaseActor::at(actor as usize).pos().x() <= base_actor.pos().x() {
                    if out != 0 {
                        let flags = DaIce::at(actor as usize).unk_10d4();
                        if (flags & 0x20) != 0 || (flags & 0x80000) != 0 {
                            platform::write_u32(out as usize, 1);
                            if platform::call3(FUN_8011F130, owner as u32, actor as u32, selector)
                                != 0
                            {
                                platform::write_u32(out as usize, 2);
                            }
                        }
                    }
                    result = 1;
                }
            }
        }
        node = platform::call2(
            FUN_80075230,
            node as u32,
            (owner + DaIce::OFFSET_UNK_460) as u32,
        ) as usize;
    }
    result
}

/// Applies an attack-strength value to one actor when the height gate passes.
///
/// # Original
/// - Ghidra: `FUN_8011F130` at `0x8011F130` (148 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011f130_FUN_8011f130.c`
///
/// # Arguments
/// * `owner` - attacking object; the strength is at `+0xC4`.
/// * `actor` - target actor; the resistance table starts at `+0x1114`.
/// * `hint` - `0` or `1`; selects the `{1.0, 0.0}` strength hint and the
///   target's per-hint resistance word.
///
/// # Returns
/// `1` when `0x800569C0` applies the hit, otherwise `0`.
///
/// # Side effects
/// May call `0x800569C0(strength, actor)`.
///
/// # Safety
/// Both objects must be live.
///
/// # Confidence
/// medium - all arithmetic is literal; the strength/resistance roles are
/// inferred from the `-2`/`-1`/`0` comparison ladder.
pub unsafe fn da_ice_check_pl_hasami_wall(owner: usize, actor: usize, hint: u32) -> u32 {
    let zero = read_f32(R2_5B54_ZERO) as f64;
    let hint_scale = read_f32(R2_5AD0_HINT_TABLE + (hint as usize) * 4);
    let mut strength = read_f32(R2_5AC8_NEG2) as f64;
    let mut apply = false;
    if ((DBaseActor::at(owner).pos_change().x() * hint_scale) as f64) <= zero {
        if ((crate::game::layouts::RecDaIceCheckPlHasamiWallActor::at(actor as usize).unk_1114((hint & 0xFF) as usize) * hint_scale) as f64) < zero {
            strength = read_f32(R2_5AFC_NEG1) as f64;
            apply = true;
        }
    } else {
        apply = true;
        strength = zero;
    }
    if apply && call_f64_u32(FUN_800569C0, strength, actor as u32) != 0 {
        1
    } else {
        0
    }
}

/// Gates the contact response on `+0x608` bit 1 and three names.
///
/// # Original
/// - Ghidra: `FUN_8011F2E0` at `0x8011F2E0` (272 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011f2e0_FUN_8011f2e0.c`
///
/// # Arguments
/// * `object` - magma-wave object; `+0x618` must be below `2`.
///
/// # Returns
/// `1` when bit 1 is set, the counter is below `2`, and at least one of the
/// `0x803758F8`/`0x80375678`/`0x803755F8` names is present; else `0`.
///
/// # Side effects
/// None beyond the three name queries.
///
/// # Safety
/// The object and its `+0x394` component must be readable.
///
/// # Confidence
/// medium - the inverted query chain and gates are literal.
pub unsafe fn da_ice_can_carry(object: usize) -> u32 {
    let ice = DaIce::at(object);
    if (ice.unk_608() & 2) == 0 {
        return 0;
    }
    if (ice.unk_618() as i32) >= 2 {
        return 0;
    }
    let base = object + DActorState::OFFSET_STATE_MGR;
    for name in [DATA_803758F8, DATA_80375678, DATA_803755F8] {
        let component = vcall0(base, 0x28) as usize;
        if vcall1(component, 0x14, name as u32) != 0 {
            return 1;
        }
    }
    0
}

/// Posts the `0x283` contact sound at the object's position.
///
/// # Original
/// - Ghidra: `FUN_8011F520` at `0x8011F520` (116 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011f520_FUN_8011f520.c`
///
/// # Arguments
/// * `object` - magma-wave object; the position is `+0xAC`/`+0xB0` with a
///   `6500.0` Z constant.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears bit 1 of `+0x620`, submits channel `6`, builds a sound record from
/// the position, and posts event `0x283`.
///
/// # Safety
/// `object` must be live and the sound manager readable.
///
/// # Confidence
/// medium - the position, channel and constants are literal; the record layout
/// follows the sibling [`wm_magma_wave_effect`].
pub unsafe fn da_ice_poison_effect(object: usize) {
    let ice = DaIce::at(object);
    let position = crate::platform::GuestLocal::<[u32; 3]>::new( [
        crate::game::layouts::RecDaIcePoisonEffectObject::at(object as usize).pos(),
        crate::game::layouts::RecDaIcePoisonEffectObject::at(object as usize).unk_b0(),
        platform::read_u32(R2_5AC4_6500),
    ]);
    ice.set_unk_620(ice.unk_620() & 0xFFFF_FFFD);
    platform::call2(FUN_800B8250, (object + DaIce::OFFSET_UNK_620) as u32, 6);
    let sound = platform::read_u32(SDA_5920_WORD);
    let mut record = crate::platform::GuestLocal::new( [0u8; 16]);
    platform::call2(
        FUN_8006A4B0,
        record.as_mut_ptr() as u32,
        position.as_ptr() as u32,
    );
    platform::call4(FUN_80198C30, sound, 0x283, record.as_ptr() as u32, 0);
}

/// Resets the object to the post-hit ground state.
///
/// # Original
/// - Ghidra: `FUN_8011F630` at `0x8011F630` (148 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011f630_FUN_8011f630.c`
///
/// # Arguments
/// * `object` - magma-wave object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the player's `+0xE8`/`+0xEC`, writes `0.0`/`-0.1875`/`1000.0` into
/// the object's motion fields, sets `+0x604 = 3`, clears `+0x608` bit 1, sets
/// `0x44` in the three descriptor words, and sets `+0x360 = 1`.
///
/// # Safety
/// `object` must be live and `0x80162590` must return a live player.
///
/// # Confidence
/// medium - every store and constant is literal; field roles are inferred.
pub unsafe fn da_ice_initialize_state_hop(object: usize) {
    // observed 0x8011F644: `r3` still holds the object, whose `+0x10` link
    // 0x80162590 reads.
    let player = crate::platform::call1(FUN_80162590, object as u32) as usize;
    crate::game::layouts::DBaseActor::at(object as usize).speed().set_x(DBaseActor::at(player as usize).speed().x());
    crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(DBaseActor::at(player as usize).speed().y());
    crate::game::layouts::DBaseActor::at(object as usize).speed().set_z(read_f32(R2_5B54_ZERO));
    crate::game::layouts::DBaseActor::at(object as usize).set_gravity(read_f32(R2_5AC0_NEG0_1875));
    crate::game::layouts::DaIce::at(object as usize).set_unk_604(3);
    crate::game::layouts::DaIce::at(object as usize).set_unk_608(crate::game::layouts::DaIce::at(object as usize).unk_608() & 0xFFFF_FFFD);
    for offset in [DaIce::OFFSET_UNK_554, DaIce::OFFSET_UNK_564, DaIce::OFFSET_UNK_574] {
        crate::game::layouts::RecDaIceInitializeStateHopObject::at(object as usize).set_unk_0(offset, crate::game::layouts::RecDaIceInitializeStateHopObject::at(object as usize).unk_0(offset) | 0x44);
    }
    crate::game::layouts::DBaseActor::at(object as usize).pos().set_z(read_f32(R2_5ABC_1000));
    crate::game::layouts::DActor::at(object as usize).set_action_state(1);
}

/// Per-frame hit handler: brakes, scans for a contact and starts the hit state.
///
/// # Original
/// - Ghidra: `FUN_8011F700` at `0x8011F700` (356 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011f700_FUN_8011f700.c`
///
/// # Arguments
/// * `object` - magma-wave object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the height-field start pair. When `+0xEC <= 0` it may halve `+0xE8`,
/// query the two contact lists and commit a response, or (when airborne) clear
/// the child's `+0x2C`, zero `+0xE8`, disable layout `+0x148`, set `+0x608`
/// bit 1 and post event `0x26F`.
///
/// observed: the `+0xE8` side word is materialised by `fcmpo` + `cror 2,1,2`
/// (`GT|EQ`) + `mfcr`/`rlwinm 3,31,31` + `cntlzw`, so it is `1` for a
/// negative `+0xE8` **and for an unordered one**; the Rust form is `!(v >= 0)`
/// (wave 227).  The following `+0xEC <= 0` gate is a plain `bc 4,2` on a
/// `cror 2,0,2` merge, which is exactly the ordered `<=` and stays as written.
///
/// # Safety
/// `object` must be live; the height-field object and child records must be
/// valid.
///
/// # Confidence
/// medium - the branch structure, masks and calls are literal; state roles are
/// inferred from the sibling handlers.
pub unsafe fn da_ice_execute_state_hop(object: usize) {
    // observed 0x8011F71C: `r3` is still the object.
    platform::call1(FUN_8006CDE0, object as u32);
    platform::call1(FUN_8006CD40, object as u32);
    let below = (!(crate::game::layouts::DBaseActor::at(object as usize).speed().x() >= 0.0)) as u32;
    if crate::game::layouts::DBaseActor::at(object as usize).speed().y() <= 0.0 {
        let state = platform::call1(FUN_80070CB0, (object + DActor::OFFSET_BC) as u32);
        if platform::call2(FUN_8006FA40, (object + DActor::OFFSET_BC) as u32, 0) != 0 {
            crate::game::layouts::DBaseActor::at(object as usize).speed().set_x(read_f32(R2_5B50_NEG_HALF) * crate::game::layouts::DBaseActor::at(object as usize).speed().x());
        }
        if platform::call1(FUN_80072BC0, (object + DActor::OFFSET_BC) as u32) == 0 {
            let mut hit = platform::call3(FUN_8011EFE0, object as u32, below, 0);
            if hit == 0 {
                hit = platform::call3(FUN_8011EEF0, object as u32, 0, 0);
            }
            if hit != 0 {
                let child = platform::call1(FUN_8011DCE0, object as u32) as usize;
                platform::call3(
                    FUN_8011EB00,
                    object as u32,
                    below ^ 1,
                    SIceChildS::at(child as usize).tag_30(),
                );
            }
        } else {
            if state == 0 {
                let child = platform::call1(FUN_8011DCE0, object as u32) as usize;
                SIceChildS::at(child as usize).set_active_2c(0);
                crate::game::layouts::DBaseActor::at(object as usize).speed().set_x(read_f32(R2_5B54_ZERO));
                platform::call1(FUN_8008C330, (object + DActor::OFFSET_CC) as u32);
                crate::game::layouts::DaIce::at(object as usize).set_unk_608(crate::game::layouts::DaIce::at(object as usize).unk_608() | 2);
                let sound = platform::read_u32(SDA_5920_WORD);
                let mut record = crate::platform::GuestLocal::new( [0u8; 16]);
                platform::call2(
                    FUN_8006A4B0,
                    record.as_mut_ptr() as u32,
                    (object + DBaseActor::OFFSET_POS) as u32,
                );
                platform::call4(FUN_80198C30, sound, 0x26F, record.as_ptr() as u32, 0);
            }
            crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(read_f32(R2_5B54_ZERO));
        }
    }
}

/// Per-frame ground follow: probes the floor, selects the height direction and
/// routes contacts.
///
/// # Original
/// - Ghidra: `FUN_8011F8D0` at `0x8011F8D0` (772 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011f8d0_FUN_8011f8d0.c`
///
/// # Arguments
/// * `object` - magma-wave object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Uses `0x80075270` once, writes the position fields, updates `+0x1EC`,
/// submits two height directions, toggles collision bits and may call
/// `0x8011EB00` with a queried id.
///
/// # Safety
/// `object` must be live; the height-field and collision state must accept the
/// position pointers.
///
/// # Confidence
/// medium - every call and store is literal; the height-field descriptor roles
/// are inferred.
pub unsafe fn da_ice_execute_state_land(object: usize) {
    let mut probe_height = crate::platform::GuestLocal::new( read_f32(R2_5B54_ZERO));
    let probe = call_f64_f64_u32_u32_ret(
        FUN_80075270,
        crate::game::layouts::DBaseActor::at(object as usize).pos().x() as f64,
        crate::game::layouts::DBaseActor::at(object as usize).pos().y() as f64,
        crate::game::layouts::DActor::at(object as usize).layer() as u32,
        ((probe_height.as_mut_ptr() as *mut f32)) as u32,
    );
    if probe == 1 {
        // observed 0x8011F91C..930: `y + +0x5B8` is formed first, then 8.0 is added.
        if read_f32(R2_5B4C_EIGHT) + (crate::game::layouts::DBaseActor::at(object as usize).pos().y() + crate::game::layouts::DaIce::at(object as usize).unk_5b8())
            <= *probe_height
        {
            let child = platform::call1(FUN_8011DCE0, object as u32) as usize;
            SIceChildS::at(child as usize).set_active_2c(1);
            // observed: the child 0x8011DCE0 returns is still in r3 for 0x800B8930.
            let child_ice = platform::call1(FUN_8011DCE0, object as u32);
            platform::call1(FUN_800B8930, child_ice);
            vcall1(object + DActorState::OFFSET_STATE_MGR, 0x18, DATA_80375738 as u32);
            return;
        }
    } else if probe == 3
        && read_f32(R2_5B28_FOUR) + crate::game::layouts::DBaseActor::at(object as usize).pos().y() <= *probe_height
    {
        let child = platform::call1(FUN_8011DCE0, object as u32) as usize;
        SIceChildS::at(child as usize).set_active_2c(1);
        // observed: the child 0x8011DCE0 returns is still in r3 for 0x800B8930.
        let child_ice = platform::call1(FUN_8011DCE0, object as u32);
        platform::call1(FUN_800B8930, child_ice);
        platform::call1(FUN_8008C380, (object + DActor::OFFSET_CC) as u32);
        wm_magma_wave_effect(object);
        let child_again = platform::call1(FUN_8011DCE0, object as u32) as usize;
        SIceChildS::at(child_again as usize).set_done_14(1);
        crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(read_f32(R2_5B60_NEG12));
        vcall1(object + DActorState::OFFSET_STATE_MGR, 0x18, DATA_80375978 as u32);
        return;
    }
    if crate::game::layouts::DActor::at(object as usize).cc().unk_a2() == 0 {
        platform::call1(FUN_8008C330, (object + DActor::OFFSET_CC) as u32);
    }
    platform::call1(FUN_8006CDE0, object as u32);
    platform::call1(FUN_8006CD40, object as u32);
    let airborne = platform::call1(FUN_80072BC0, (object + DActor::OFFSET_BC) as u32);
    if airborne != 0 {
        crate::game::layouts::DBaseActor::at(object as usize).pos().set_x(crate::game::layouts::DBaseActor::at(object as usize).pos().x() + crate::game::layouts::DActor::at(object as usize).bc().unk_20());
        crate::game::layouts::DBaseActor::at(object as usize).pos().set_y(crate::game::layouts::DBaseActor::at(object as usize).pos().y() + crate::game::layouts::DActor::at(object as usize).bc().unk_24());
        crate::game::layouts::DBaseActor::at(object as usize).pos().set_z(crate::game::layouts::DBaseActor::at(object as usize).pos().z() + crate::game::layouts::DActor::at(object as usize).bc().unk_28());
        crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(read_f32(R2_5B54_ZERO));
    }
    if (crate::game::layouts::DActor::at(object as usize).bc().unk_88() & 0x8000) == 0 {
        crate::game::layouts::DaIce::at(object as usize).set_unk_564(crate::game::layouts::DaIce::at(object as usize).unk_564() | 0x8000_0000);
    }
    platform::call2(FUN_8006EF40, (object + DActor::OFFSET_BC) as u32, airborne);
    let mut directions = crate::platform::GuestLocal::<[u32; 4]>::new( [0; 4]);
    directions[0] = read_f32(R2_5AB8_ONE).to_bits();
    directions[1] = read_f32(R2_5AB4_NEG1).to_bits();
    let first = ((crate::game::layouts::DBaseActor::at(object as usize).pos().x() - crate::game::layouts::DActor::at(object as usize).bc().unk_4c()) < 0.0) as usize;
    platform::call2(
        FUN_80072CB0,
        (object + DActor::OFFSET_BC) as u32,
        directions.as_ptr().add(first) as u32,
    );
    platform::call2(
        FUN_80072CB0,
        (object + DActor::OFFSET_BC) as u32,
        directions.as_ptr().add(first ^ 1) as u32,
    );
    if (crate::game::layouts::DActor::at(object as usize).bc().unk_88() & 0x8000) != 0
        && (crate::game::layouts::DActor::at(object as usize).unk_34a() & 4) != 0
        && vcall60_0(object, 0xE0) == 0
    {
        crate::game::layouts::DActor::at(object as usize).set_unk_34a(crate::game::layouts::DActor::at(object as usize).unk_34a() & 0xFB);
    }
    if platform::call1(FUN_80065110, object as u32) == 0 {
        let mut id = crate::platform::GuestLocal::<u32>::new( 0xFFFF_FFFF);
        if platform::call2(
            FUN_8011EDA0,
            object as u32,
            ((id.as_mut_ptr() as *mut u32)) as u32,
        ) == 0
        {
            if airborne == 0 {
                crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(read_f32(R2_5B54_ZERO));
                vcall1(object + DActorState::OFFSET_STATE_MGR, 0x18, DATA_803758B8 as u32);
            }
        } else {
            let tag = platform::call1(FUN_800B2EE0, 2);
            platform::call3(FUN_8011EB00, object as u32, tag, *id);
        }
    } else {
        let tag = platform::call1(FUN_800B2EE0, 2);
        platform::call3(FUN_8011EB00, object as u32, tag, 0xFFFF_FFFF);
    }
}

/// Applies the object's positional offsets to the shared player position.
///
/// # Original
/// - Ghidra: `FUN_8011FC00` at `0x8011FC00` (156 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011fc00_FUN_8011fc00.c`
///
/// # Arguments
/// * `object` - magma-wave object; offsets are `+0x584..+0x58C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xAC..+0xB4` of the object returned by `0x80162590`, then submits a
/// queried contact id through `0x8011EB00` when one is found.
///
/// # Safety
/// `object` must be live and `0x80162590` must return a live player.
///
/// # Confidence
/// high - all three reads, three writes and the query are literal.
pub unsafe fn da_ice_execute_state_cover(object: usize) {
    let target = crate::platform::call1(FUN_80162590, object as u32) as usize;
    let x = DBaseActor::at(target as usize).pos().x();
    let y = DBaseActor::at(target as usize).pos().y();
    let z = DBaseActor::at(target as usize).pos().z() - crate::game::layouts::DaIce::at(object as usize).unk_58c();
    crate::game::layouts::DBaseActor::at(object as usize).pos().set_z(z);
    crate::game::layouts::DBaseActor::at(object as usize).pos().set_y(y - crate::game::layouts::DaIce::at(object as usize).unk_588());
    crate::game::layouts::DBaseActor::at(object as usize).pos().set_x(x - crate::game::layouts::DaIce::at(object as usize).unk_584());
    let mut id = crate::platform::GuestLocal::<u32>::new( 0xFFFF_FFFF);
    if platform::call2(
        FUN_8011EDA0,
        object as u32,
        ((id.as_mut_ptr() as *mut u32)) as u32,
    ) != 0
    {
        let tag = platform::call1(FUN_800B2EE0, 2);
        platform::call3(FUN_8011EB00, object as u32, tag, *id);
    }
}

/// Advances the object's state machine, slope angle and ground follow.
///
/// # Original
/// - Ghidra: `FUN_8011FED0` at `0x8011FED0` (424 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011fed0_FUN_8011fed0.c`
///
/// # Arguments
/// * `object` - magma-wave object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the two spin/slope handlers, steps the `+0x360` state (`1`/`2`) with the
/// per-mode tables at `0x802F4CA0`/`0x802F4C80`, probes the ground into
/// `+0x5F4`, and either enters the ground state or re-tags the component with
/// `0x803757B8`.
///
/// # Safety
/// `object` must be live; the GQR handlers and the ground probe must accept the
/// position.
///
/// # Confidence
/// medium - the state arithmetic and calls are literal; the child id roles are
/// inferred. `0x8011DA30` is called with `object` even though Ghidra prints no
/// argument.
pub unsafe fn da_ice_execute_state_float(object: usize) {
    platform::call1(FUN_8011DA30, object as u32);
    platform::call1(FUN_8011DAB0, object as u32);
    platform::call1(FUN_8006CD40, object as u32);
    let state = crate::game::layouts::DActor::at(object as usize).action_state();
    if state == 1 {
        let clamp = read_f32(R2_5AA4_0_025);
        let mut speed =
            read_f32(R2_5AA8_0_003) + crate::game::layouts::DaIce::at(object as usize).unk_5cc();
        crate::game::layouts::DaIce::at(object as usize).set_unk_5cc(speed);
        if clamp <= speed {
            speed = clamp;
            crate::game::layouts::DaIce::at(object as usize).set_unk_5cc(speed);
        }
        if platform::call2(FUN_8011EE80, object as u32, 0) != 0 {
            let index = crate::game::layouts::DaIce::at(object as usize).unk_618() as usize;
            let value =
                crate::game::layouts::GlbDataAt802f4ca0::at(DATA_802F4CA0 as usize).unk_0(index);
            crate::game::layouts::DaIce::at(object as usize).set_unk_5cc(read_f32(R2_5AE0_0_05));
            crate::game::layouts::DaIce::at(object as usize).set_unk_5c8(f32::from_bits(value));
            crate::game::layouts::DActor::at(object as usize).set_action_state(2);
        }
    } else if state == 2 {
        let mut flag = crate::platform::GuestLocal::<u32>::at_frame(0x8, 0);
        if platform::call2(
            FUN_8011EE80,
            object as u32,
            (flag.as_mut_ptr() as *mut u32) as u32,
        ) == 0
        {
            let index = crate::game::layouts::DaIce::at(object as usize).unk_618() as usize;
            let value =
                crate::game::layouts::GlbDataAt802f4c80::at(DATA_802F4C80 as usize).unk_0(index);
            crate::game::layouts::DaIce::at(object as usize).set_unk_5cc(read_f32(R2_5B54_ZERO));
            crate::game::layouts::DaIce::at(object as usize).set_unk_5c8(f32::from_bits(value));
            crate::game::layouts::DActor::at(object as usize).set_action_state(1);
        } else if *flag != 0 {
            crate::game::layouts::DaIce::at(object as usize).set_unk_5c0(2);
            vcall1(
                object + DActorState::OFFSET_STATE_MGR,
                0x18,
                DATA_803756F8 as u32,
            );
            return;
        }
    }
    call_f64_f64_u32_u32_ret(
        FUN_80075270,
        crate::game::layouts::DBaseActor::at(object as usize)
            .pos()
            .x() as f64,
        crate::game::layouts::DBaseActor::at(object as usize)
            .pos()
            .y() as f64,
        crate::game::layouts::DActor::at(object as usize).layer() as u32,
        (object + DaIce::OFFSET_UNK_5F4) as u32,
    );
    let limit = crate::game::layouts::DaIce::at(object as usize).unk_5f4()
        - read_f32(R2_5B5C_HALF) * crate::game::layouts::DaIce::at(object as usize).unk_5b8();
    if !(crate::game::layouts::DBaseActor::at(object as usize)
        .pos()
        .y()
        >= limit)
    {
        if platform::call2(FUN_8006EF40, (object + DActor::OFFSET_BC) as u32, 0) != 0 {
            platform::call1(0x8011_EBB0, object as u32);
        }
    } else {
        vcall1(
            object + DActorState::OFFSET_STATE_MGR,
            0x18,
            DATA_803757B8 as u32,
        );
    }
}

/// Releases the iceball actor when the delete flag is positive.
///
/// # Original
/// - Ghidra: `FUN_80123130` at `0x80123130` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80123130_FUN_80123130.c`
///
/// # Arguments
/// * `actor` - iceball actor; may be null.
/// * `count` - delete flag; the free call runs only when it is positive.
///
/// # Returns
/// `actor`, unchanged (release-callback convention).
///
/// # Side effects
/// Runs the `0x8015F800` teardown and, when `count > 0`, frees the actor with
/// `0x802B9280`.
///
/// # Safety
/// A non-null `actor` must be a live iceball object.
///
/// # Confidence
/// high - the null guard, the teardown call and the signed free test are literal.
pub unsafe fn s_f_state_id_c_da_ice_c_dt(actor: usize, count: i32) -> usize {
    if actor != 0 {
        platform::call2(FUN_8015F800, actor as u32, 0);
        if count > 0 {
            platform::call1(FUN_802B9280, actor as u32);
        }
    }
    actor
}

/// Forwards two words to the dispenser destructor `0x802DCBFC`.
///
/// # Original
/// - Ghidra: `FUN_80123250` at `0x80123250` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80123250_FUN_80123250.c`
///
/// # Arguments
/// * `first` - original first argument, forwarded as the third word.
/// * `second` - original second argument, forwarded as the first two words.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One call to `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// `second` must be a dispenser object and `first` a word it accepts.
///
/// # Confidence
/// high - the argument permutation is literal.
pub unsafe fn s_f_state_id_c_da_ice_c_execute_state(first: u32, second: u32) {
    // observed: the export passes param_2 twice and param_1 third.
    interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second, byte-identical copy of [`s_f_state_id_c_da_ice_c_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80123280` at `0x80123280` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80123280_FUN_80123280.c`
///
/// # Arguments
/// * `first` - original first argument, forwarded as the third word.
/// * `second` - original second argument, forwarded as the first two words.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One call to `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// `second` must be a dispenser object and `first` a word it accepts.
///
/// # Confidence
/// high - the argument permutation is literal.
pub unsafe fn s_f_state_id_c_da_ice_c_finalize_state(first: u32, second: u32) {
    interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
/// Clears the `0x40000000` status bit and zeroes one field of a global record.
///
/// # Original
/// - Ghidra: `FUN_80120cf0` at `0x80120CF0` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80120cf0_FUN_80120cf0.c`
///
/// # Arguments
/// * `object` - WorldMap actor whose `+0x574` flag word is updated.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears bit `0x40000000` of `+0x574`, then writes `0` at `+0x2C` of the
/// record returned by `0x8011DCE0`.
///
/// # Safety
/// `object` must be live and the `0x8011DCE0` result must be writable.
///
/// # Confidence
/// high - the mask, the call and the single store are literal.
pub unsafe fn da_ice_finalize_state_fall(object: usize) {
    crate::game::layouts::DaIce::at(object as usize).set_unk_574(crate::game::layouts::DaIce::at(object as usize).unk_574() & 0xBFFF_FFFF);
    let record = crate::platform::call1(FUN_8011DCE0, object as u32) as usize;
    SIceChildS::at(record as usize).set_active_2c(0);
}

/// Resolves the `+0x5C4` player handle and hands the actor to it.
///
/// # Original
/// - Ghidra: `FUN_80121440` at `0x80121440` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80121440_FUN_80121440.c`
///
/// # Arguments
/// * `object` - WorldMap actor; `+0x5C4` holds the owning player handle.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8012E510(player, object)`, clears the low two bits of `+0x12C`,
/// sets bit `0x20` of `+0x178` and runs `0x8011D450(object)`.
///
/// # Safety
/// `object` and the player resolved by `0x8005F900` must be live.
///
/// # Confidence
/// medium - every store and call is literal; `0x8005F900` is printed with a
/// `void` prototype although its `r3` result is passed on, so the return is
/// taken as the player pointer (the call sites at `0x80123740` do the same).
pub unsafe fn da_ice_finalize_state_carry(object: usize) {
    let player = platform::call1(FUN_8005F900, crate::game::layouts::DaIce::at(object as usize).unk_5c4());
    platform::call2(FUN_8012E510, player, object as u32);
    crate::game::layouts::DActor::at(object as usize).set_unk_12c(crate::game::layouts::DActor::at(object as usize).unk_12c() & 0xFFFF_FFFC);
    crate::game::layouts::DActor::at(object as usize).cc().set_unk_30(crate::game::layouts::DActor::at(object as usize).cc().unk_30() | 0x20);
    platform::call1(FUN_8011D450, object as u32);
}

/// Applies an eight-word placement record and updates the tile extents.
///
/// # Original
/// - Ghidra: `FUN_8011C040` at `0x8011C040` (180 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011c040_FUN_8011c040.c`
///
/// # Arguments
/// * `object` - course-background object.
/// * `arg` - forwarded to [`da_ice_init_size`] through the lost register pair.
/// * `source` - pointer to the eight-word record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the four placement helpers, copies the record to the stack, calls
/// `0x8011C630` and posts two `+0x620` layout events.
///
/// # Safety
/// `source` must point at eight readable words; the object and its `+0x394`
/// component must be live.
///
/// # Confidence
/// medium - Ghidra prints the first call with no arguments, so the forwarding
/// of `object`/`arg` to `0x8011C100` is inferred from its signature.
pub unsafe fn da_ice_set_info(object: usize, arg: u32, source: usize) {
    platform::call2(W89_FUN_8011C100, object as u32, arg);
    platform::call1(W89_FUN_8011C190, object as u32);
    platform::call1(W89_FUN_8011C2B0, object as u32);
    platform::call1(W89_FUN_8011C310, object as u32);
    let mut record = crate::platform::GuestLocal::new( [0u32; 8]);
    for (index, word) in record.iter_mut().enumerate() {
        *word = crate::game::layouts::RecDaIceSetInfoSource::at(source as usize).unk_0(index);
    }
    platform::call2(
        W89_FUN_8011C630,
        object as u32,
        record.as_mut_ptr() as u32,
    );
    platform::call2(W89_FUN_800B8250, (object + DaIce::OFFSET_UNK_620) as u32, 0);
    platform::call2(W89_FUN_800B8250, (object + DaIce::OFFSET_UNK_620) as u32, 1);
}

/// Applies one eight-float placement record.
///
/// Stores the source position at `+0xDC`, scales it by the per-player
/// `0x803755A0` vector into `+0x5B4`, and derives `+0xD0`/`+0xD4`/`+0xD8`.
///
/// # Original
/// - Ghidra: `FUN_8011C100` at `0x8011C100` (132 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011c100_FUN_8011c100.c`
///
/// # Arguments
/// * `object` - course-background object.
/// * `source` - pointer to at least three floats (position).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xD0..+0xE4` and `+0x5B4..+0x5BC`.
///
/// # Safety
/// `source` must point at three readable floats.
///
/// # Confidence
/// high - the table stride, the three scale factors and every store are
/// literal.
pub unsafe fn da_ice_init_size(object: usize, source: usize) {
    let m_vec3 = MVec3::at(source);
    let base_actor = DBaseActor::at(object);
    let ice = DaIce::at(object);
    let index = (FBase::at(object).params() & 0xF) as usize;
    let x = m_vec3.x();
    let y = m_vec3.y();
    let z = m_vec3.z();
    base_actor.scale().set_x(x);
    base_actor.scale().set_y(y);
    base_actor.scale().set_z(z);
    let scale_x = crate::game::layouts::GlbW89TblAt803755a0::at(W89_TBL_803755A0 as usize).unk_0(index);
    let scale_y = crate::game::layouts::GlbW89TblAt803755a0::at(W89_TBL_803755A0 as usize).unk_4(index);
    let scale_z = crate::game::layouts::GlbW89TblAt803755a0::at(W89_TBL_803755A0 as usize).unk_8(index);
    let scaled_y = y * scale_y;
    ice.set_unk_5b4(x * scale_x);
    ice.set_unk_5b8(scaled_y);
    ice.set_unk_5bc(z * scale_z);
    crate::game::layouts::RecDaIceInitSizeObject::at(object as usize).set_center_offset( platform::read_u32(W89_R2_5B54_ZERO));
    base_actor.center_offset().set_y(read_f32(W89_R2_5B5C_HALF) * scaled_y);
    crate::game::layouts::RecDaIceInitSizeObject::at(object as usize).set_unk_d8( platform::read_u32(W89_R2_5B54_ZERO));
}

/// Classifies the tile extent product into four size classes.
///
/// # Original
/// - Ghidra: `FUN_8011C2B0` at `0x8011C2B0` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011c2b0_FUN_8011c2b0.c`
///
/// # Arguments
/// * `object` - course-background object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x618` as `0`, `1`, `2` or `3` for the `600`/`1536`/`3072`
/// thresholds.
///
/// # Safety
/// `object + 0x5B4 .. +0x61C` must be readable/writable.
///
/// # Confidence
/// high - the product and the three ordered thresholds are literal.
pub unsafe fn da_ice_init_weight(object: usize) {
    let ice = DaIce::at(object);
    let extent = ice.unk_5b4() * ice.unk_5b8();
    if extent < read_f32(W89_R2_5B48_600) {
        ice.set_unk_618(0);
    } else if extent < read_f32(W89_R2_5B44_1536) {
        ice.set_unk_618(1);
    } else if extent < read_f32(W89_R2_5B40_3072) {
        ice.set_unk_618(2);
    } else {
        ice.set_unk_618(3);
    }
}

/// Tests the tile placement, optionally running the fallback probe.
///
/// # Original
/// - Ghidra: `FUN_8011C6E0` at `0x8011C6E0` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011c6e0_FUN_8011c6e0.c`
///
/// # Arguments
/// * `object` - course-background object.
/// * `try_fallback` - when zero, the `0x8011C8B0` probe is skipped.
///
/// # Returns
/// `1` when the primary test or the fallback probe succeeds, otherwise `0`.
///
/// # Side effects
/// Calls `0x8011C750` and, when needed, `0x8011C8B0`.
///
/// # Safety
/// `object` and the collision state behind both probes must be live.
///
/// # Confidence
/// medium - both probes are GQR-reconstruction records, so only their return
/// booleans are used; Ghidra also drops the object argument on `0x8011C750`.
pub unsafe fn da_ice_check_instant_break(object: usize, try_fallback: i32) -> u32 {
    let first = platform::call1(W89_FUN_8011C750, object as u32);
    if first != 0 {
        return 1;
    }
    if try_fallback == 0 {
        return 0;
    }
    u32::from(platform::call1(W89_FUN_8011C8B0, object as u32) != 0)
}

/// Probes the ground below the object and stores the height at `+0x5F4`.
///
/// # Original
/// - Ghidra: `FUN_801202A0` at `0x801202A0` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801202a0_FUN_801202a0.c`
///
/// # Arguments
/// * `object` - fall/contact actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs `0x80075270` with the `+0xAC`/`+0xB0` position and the `+0x38F` probe
/// byte, then zeroes `+0xE8`, the `+0x5F0` halfword and `+0x5F8`, and sets bit
/// `0x80` in `+0x564`.
///
/// # Safety
/// `object` must be live and its height-field handle readable.
///
/// # Confidence
/// high - the probe call, four stores and the mask are literal.
pub unsafe fn da_ice_initialize_state_float_wait(object: usize) {
    let _ = call_f64_f64_u32_u32_ret(
        FUN_80075270,
        crate::game::layouts::DBaseActor::at(object as usize).pos().x() as f64,
        crate::game::layouts::DBaseActor::at(object as usize).pos().y() as f64,
        crate::game::layouts::DActor::at(object as usize).layer() as u32,
        (object + DaIce::OFFSET_UNK_5F4) as u32,
    );
    crate::game::layouts::DBaseActor::at(object as usize).speed().set_x(read_f32(R2_5B54_ZERO));
    crate::game::layouts::DaIce::at(object as usize).set_unk_5f0(0);
    crate::game::layouts::DaIce::at(object as usize).set_unk_5f8(0);
    crate::game::layouts::DaIce::at(object as usize).set_unk_564(crate::game::layouts::DaIce::at(object as usize).unk_564() | 0x80);
}

/// Initialises the fall state and the child record for a fresh fall.
///
/// # Original
/// - Ghidra: `FUN_80120720` at `0x80120720` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80120720_FUN_80120720.c`
///
/// # Arguments
/// * `object` - fall/contact actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x2C` of the `0x8011DCE0` child, stores `0.4` at `+0x5C8`, `0.0`
/// at `+0x5CC`, zero at the `+0x5D0` halfword and `1` at `+0x360`.
///
/// # Safety
/// `object` and the child record must be writable.
///
/// # Confidence
/// high - every store and the child call are literal.
pub unsafe fn da_ice_initialize_state_toge_float(object: usize) {
    let child = da_ice_get_manager(object) as usize;
    SIceChildS::at(child as usize).set_active_2c(0);
    crate::game::layouts::DaIce::at(object as usize).set_unk_5c8(read_f32(W91_R2_5A7C_0_4));
    crate::game::layouts::DaIce::at(object as usize).set_unk_5cc(read_f32(R2_5B54_ZERO));
    crate::game::layouts::DaIce::at(object as usize).set_unk_5d0((0) as i16);
    crate::game::layouts::DActor::at(object as usize).set_action_state(1);
}

/// Runs the two-state fall/contact machine and the ground follow.
///
/// # Original
/// - Ghidra: `FUN_80120780` at `0x80120780` (400 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80120780_FUN_80120780.c`
///
/// # Arguments
/// * `object` - fall/contact actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances `+0x5CC` by `0.003` with the `0.03` clamp, switches `+0x360`
/// between `1` and `2` on the `0x8011EE80` contact scan, selects the `+0x5C8`
/// speed from the `0x802F4C90` table, probes the ground into `+0x5F4`, clamps
/// `+0xB0`, and posts `0x80375838` or runs `0x8011EBB0` from the height gate.
///
/// # Safety
/// `object` and its height-field handle must be live.
///
/// # Confidence
/// medium - the arithmetic and calls are literal; the fall-state roles of
/// `+0x360`/`+0x5C8`/`+0x5CC` are inferred from this pair of handlers.
pub unsafe fn da_ice_execute_state_toge_float(object: usize) {
    let _ = da_ice_get_manager(object);
    platform::call1(FUN_8011DAB0, object as u32);
    platform::call1(FUN_8006CD40, object as u32);
    if crate::game::layouts::DActor::at(object as usize).action_state() == 1 {
        let limit = read_f32(W91_R2_5A78_0_03);
        let next = crate::game::layouts::DaIce::at(object as usize).unk_5cc() + read_f32(R2_5AA8_0_003);
        crate::game::layouts::DaIce::at(object as usize).set_unk_5cc(next);
        if limit <= next {
            crate::game::layouts::DaIce::at(object as usize).set_unk_5cc(limit);
        }
        if platform::call2(FUN_8011EE80, object as u32, 0) != 0 {
            crate::game::layouts::DaIce::at(object as usize).set_unk_5cc(limit);
            crate::game::layouts::DaIce::at(object as usize).set_unk_5c8(read_f32(W91_R2_5A8C_0_3));
            crate::game::layouts::DActor::at(object as usize).set_action_state(2);
        }
    } else if crate::game::layouts::DActor::at(object as usize).action_state() == 2 {
        let mut contact = crate::platform::GuestLocal::<u32>::new( 0u32);
        let hit = platform::call2(
            FUN_8011EE80,
            object as u32,
            ((contact.as_mut_ptr() as *mut u32)) as u32,
        );
        if hit == 0 {
            crate::game::layouts::DaIce::at(object as usize).set_unk_5cc(read_f32(R2_5B54_ZERO));
            crate::game::layouts::DaIce::at(object as usize).set_unk_5c8(crate::game::layouts::GlbW91DataAt802f4c90::at(W91_DATA_802F4C90 as usize).unk_0(crate::game::layouts::DaIce::at(object as usize).unk_618() as usize));
            crate::game::layouts::DActor::at(object as usize).set_action_state(1);
        } else if *contact != 0 {
            crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed(read_f32(W91_R2_5A74_NEG0_1));
            crate::game::layouts::DaIce::at(object as usize).set_unk_5cc(read_f32(R2_5B54_ZERO));
        }
    }
    let _ = call_f64_f64_u32_u32_ret(
        FUN_80075270,
        crate::game::layouts::DBaseActor::at(object as usize).pos().x() as f64,
        crate::game::layouts::DBaseActor::at(object as usize).pos().y() as f64,
        crate::game::layouts::DActor::at(object as usize).layer() as u32,
        (object + DaIce::OFFSET_UNK_5F4) as u32,
    );
    let floor = crate::game::layouts::DaIce::at(object as usize).unk_5f4()
        - read_f32(R2_5B5C_HALF) * crate::game::layouts::DaIce::at(object as usize).unk_5b8();
    if floor <= crate::game::layouts::DBaseActor::at(object as usize).pos().y() {
        crate::game::layouts::DBaseActor::at(object as usize).pos().set_y(floor);
    }
    if platform::call2(FUN_8006EF40, (object + DActor::OFFSET_BC) as u32, 0) == 0 {
        if crate::game::layouts::DaIce::at(object as usize).unk_5dc() != 0 {
            vcall1(object + DActorState::OFFSET_STATE_MGR, 0x18, W91_DATA_80375838 as u32);
        }
    } else {
        crate::platform::in_frame(0x8011_EBB0, || da_ice_floatbreak_req(object));
    }
}

/// Second fall variant: clamps the descent at `0.05` and owns two speed tables.
///
/// # Original
/// - Ghidra: `FUN_80120950` at `0x80120950` (364 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80120950_FUN_80120950.c`
///
/// # Arguments
/// * `object` - fall/contact actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances `+0x5CC` by `0.005` with the `0.05` clamp, switches `+0x360`
/// between `1` and `2`, writes the `0x802F4CA0`/`0x802F4C80` table entries to
/// `+0x5C8`, probes the ground into `+0x5F4` and clamps `+0xB0`; a non-zero
/// height state runs `0x8011EBB0`.
///
/// # Safety
/// `object` and its height-field handle must be live.
///
/// # Confidence
/// medium - the constants and calls are literal; the state roles are inferred
/// from [`da_ice_execute_state_toge_float`].
pub unsafe fn da_ice_execute_state_shake_float(object: usize) {
    platform::call1(FUN_8011DAB0, object as u32);
    platform::call1(FUN_8006CD40, object as u32);
    if crate::game::layouts::DActor::at(object as usize).action_state() == 1 {
        let limit = read_f32(R2_5AE0_0_05);
        let next = crate::game::layouts::DaIce::at(object as usize).unk_5cc() + read_f32(W91_R2_5A70_0_005);
        crate::game::layouts::DaIce::at(object as usize).set_unk_5cc(next);
        if limit <= next {
            crate::game::layouts::DaIce::at(object as usize).set_unk_5cc(limit);
        }
        if platform::call2(FUN_8011EE80, object as u32, 0) != 0 {
            crate::game::layouts::DaIce::at(object as usize).set_unk_5cc(limit);
            crate::game::layouts::DaIce::at(object as usize).set_unk_5c8(crate::game::layouts::GlbDataAt802f4ca0::at(DATA_802F4CA0 as usize).unk_0_f32(crate::game::layouts::DaIce::at(object as usize).unk_618() as usize));
            crate::game::layouts::DActor::at(object as usize).set_action_state(2);
        }
    } else if crate::game::layouts::DActor::at(object as usize).action_state() == 2 {
        let mut contact = crate::platform::GuestLocal::<u32>::new( 0u32);
        let hit = platform::call2(
            FUN_8011EE80,
            object as u32,
            ((contact.as_mut_ptr() as *mut u32)) as u32,
        );
        if hit == 0 {
            crate::game::layouts::DaIce::at(object as usize).set_unk_5cc(read_f32(R2_5B54_ZERO));
            crate::game::layouts::DaIce::at(object as usize).set_unk_5c8(crate::game::layouts::GlbDataAt802f4c80::at(DATA_802F4C80 as usize).unk_0_f32(crate::game::layouts::DaIce::at(object as usize).unk_618() as usize));
            crate::game::layouts::DActor::at(object as usize).set_action_state(1);
        } else if *contact != 0 {
            crate::game::layouts::DBaseActor::at(object as usize).set_forward_speed(read_f32(W91_R2_5A74_NEG0_1));
            crate::game::layouts::DaIce::at(object as usize).set_unk_5cc(read_f32(R2_5B54_ZERO));
        }
    }
    let _ = call_f64_f64_u32_u32_ret(
        FUN_80075270,
        crate::game::layouts::DBaseActor::at(object as usize).pos().x() as f64,
        crate::game::layouts::DBaseActor::at(object as usize).pos().y() as f64,
        crate::game::layouts::DActor::at(object as usize).layer() as u32,
        (object + DaIce::OFFSET_UNK_5F4) as u32,
    );
    let floor = crate::game::layouts::DaIce::at(object as usize).unk_5f4()
        - read_f32(R2_5B5C_HALF) * crate::game::layouts::DaIce::at(object as usize).unk_5b8();
    if floor <= crate::game::layouts::DBaseActor::at(object as usize).pos().y() {
        crate::game::layouts::DBaseActor::at(object as usize).pos().set_y(floor);
    }
    if platform::call2(FUN_8006EF40, (object + DActor::OFFSET_BC) as u32, 0) != 0 {
        crate::platform::in_frame(0x8011_EBB0, || da_ice_floatbreak_req(object));
    }
}

/// Arms the 120-frame fall timer and zeroes the vertical motion.
///
/// # Original
/// - Ghidra: `FUN_80120AC0` at `0x80120AC0` (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80120ac0_FUN_80120ac0.c`
///
/// # Arguments
/// * `object` - fall/contact actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores `0x78` at `+0x604`, zeroes `+0xE8`/`+0xEC`/`+0xF0`, calls
/// `0x8008C330(+0x148)` and sets bit `0x80000000` in `+0x554`.
///
/// # Safety
/// `object` and its layout channel must be live.
///
/// # Confidence
/// high - the timer, three zero stores, call and mask are literal.
pub unsafe fn da_ice_initialize_state_air(object: usize) {
    let zero = read_f32(R2_5B54_ZERO);
    crate::game::layouts::DaIce::at(object as usize).set_unk_604(0x78);
    crate::game::layouts::DBaseActor::at(object as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(object as usize).speed().set_z(zero);
    platform::call1(FUN_8008C330, (object + DActor::OFFSET_CC) as u32);
    crate::game::layouts::DaIce::at(object as usize).set_unk_554(crate::game::layouts::DaIce::at(object as usize).unk_554() | 0x8000_0000);
}

/// Copies the ground height and chooses the reset impulse from a name test.
///
/// # Original
/// - Ghidra: `FUN_80120C70` at `0x80120C70` (124 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80120c70_FUN_80120c70.c`
///
/// # Arguments
/// * `object` - fall/contact actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores `+0xB0` at `+0x5FC`, asks the `+0x394` component for its child and
/// tests name `0x80375878`; writes `-0.1875` to `+0x114` on a match, `-1.0`
/// otherwise.
///
/// # Safety
/// `object` and its `+0x394` component must be live.
///
/// # Confidence
/// medium - both calls and the two constants are literal; the two branch
/// meanings are inferred from the surrounding reset handlers.
pub unsafe fn da_ice_initialize_state_fall(object: usize) {
    let _ = da_ice_get_manager(object);
    crate::game::layouts::DaIce::at(object as usize).set_unk_5fc(f32::from_bits(crate::game::layouts::DBaseActor::at(object as usize).pos().y().to_bits()));
    let component = vcall0(object + DActorState::OFFSET_STATE_MGR, 0x2C) as usize;
    let matched = vcall1(component, 0x14, DATA_80375878 as u32);
    crate::game::layouts::DBaseActor::at(object as usize).set_gravity(read_f32(if matched == 0 {
            R2_5AC0_NEG0_1875
        } else {
            R2_5AFC_NEG1
        }));
}

/// Resets the child record and enters the 30-frame recovery state.
///
/// # Original
/// - Ghidra: `FUN_80120FD0` at `0x80120FD0` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80120fd0_FUN_80120fd0.c`
///
/// # Arguments
/// * `object` - fall/contact actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets the child's `+0x2C` to `1` and copies `+0x08` to `+0x04`, calls
/// `0x800B8B30`, clears `+0x5DC` and `+0x608` bits `0`/`1`, stores `0x408` at
/// `+0x530`, `0.06` at `+0x11C`, zero at `+0xF4`, scales `+0xEC` by `0.8`,
/// clears the `+0x104` halfword and sets `+0x604 = 0x1E`.
///
/// # Safety
/// `object` and the child record must be writable.
///
/// # Confidence
/// high - every store, constant and the child call are literal.
pub unsafe fn da_ice_initialize_state_dive(object: usize) {
    let child = da_ice_get_manager(object) as usize;
    SIceChildS::at(child as usize).set_active_2c(1);
    SIceChildS::at(child as usize).set_state_04(SIceChildS::at(child as usize).saved_08());
    // observed: the child is still in r3 for 0x800B8B30.
    platform::call1(W91_FUN_800B8B30, child as u32);
    crate::game::layouts::DaIce::at(object as usize).set_unk_5dc(0);
    crate::game::layouts::DaIce::at(object as usize).set_unk_608(crate::game::layouts::DaIce::at(object as usize).unk_608() & 0xFFFF_FFFC);
    crate::game::layouts::DaIce::at(object as usize).set_unk_530(0x408);
    crate::game::layouts::DBaseActor::at(object as usize).set_accel(read_f32(W91_R2_5AB0_0_06));
    crate::game::layouts::DBaseActor::at(object as usize).speed_target().set_x(read_f32(R2_5B54_ZERO));
    crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(crate::game::layouts::DBaseActor::at(object as usize).speed().y() * read_f32(W91_R2_5A50_0_8));
    crate::game::layouts::DBaseActor::at(object as usize).angle().set_z((0) as i16);
    crate::game::layouts::DaIce::at(object as usize).set_unk_604(0x1E);
}

/// Alternate recovery entry: `0.25` impulse scale, `-2500` depth and state `8`.
///
/// # Original
/// - Ghidra: `FUN_801211E0` at `0x801211E0` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801211e0_FUN_801211e0.c`
///
/// # Arguments
/// * `object` - fall/contact actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets the child's `+0x2C` to `1` and copies `+0x08` to `+0x04`, calls
/// `0x800B8B30`, clears `+0x5DC` and `+0x608` bits `0`/`1`, stores `8` at
/// `+0x530`, `0.35` at `+0x11C`, zero at `+0xF4`, scales `+0xEC` by `0.25`,
/// writes `-2500` at `+0xB4`, clears the `+0x104` halfword and sets
/// `+0x604 = 0x1E`.
///
/// # Safety
/// `object` and the child record must be writable.
///
/// # Confidence
/// high - every store, constant and the child call are literal.
pub unsafe fn da_ice_initialize_state_yogan_dive(object: usize) {
    let child = da_ice_get_manager(object) as usize;
    SIceChildS::at(child as usize).set_active_2c(1);
    SIceChildS::at(child as usize).set_state_04(SIceChildS::at(child as usize).saved_08());
    // observed: the child is still in r3 for 0x800B8B30.
    platform::call1(W91_FUN_800B8B30, child as u32);
    crate::game::layouts::DaIce::at(object as usize).set_unk_5dc(0);
    crate::game::layouts::DaIce::at(object as usize).set_unk_530(8);
    crate::game::layouts::DaIce::at(object as usize).set_unk_608(crate::game::layouts::DaIce::at(object as usize).unk_608() & 0xFFFF_FFFC);
    crate::game::layouts::DBaseActor::at(object as usize).set_accel(read_f32(W91_R2_5A44_0_35));
    crate::game::layouts::DBaseActor::at(object as usize).speed_target().set_x(read_f32(R2_5B54_ZERO));
    crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(crate::game::layouts::DBaseActor::at(object as usize).speed().y() * read_f32(W91_R2_5A48_0_25));
    crate::game::layouts::DBaseActor::at(object as usize).pos().set_z(read_f32(W91_R2_5A40_NEG2500));
    crate::game::layouts::DBaseActor::at(object as usize).angle().set_z((0) as i16);
    crate::game::layouts::DaIce::at(object as usize).set_unk_604(0x1E);
}

/// Prepares the slide/roll state and its two offset floats.
///
/// # Original
/// - Ghidra: `FUN_80121390` at `0x80121390` (168 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80121390_FUN_80121390.c`
///
/// # Arguments
/// * `object` - fall/contact actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets the child's `+0x2C` to `1` and copies `+0x08` to `+0x04`, calls
/// `0x800B8B30`, clears `+0x5DC`, runs `0x8011D590`, writes byte `9` at
/// `+0x175`, clears bit `0x20` in `+0x178`, builds `1.0 + 0.5 *` the `+0x5B4`
/// and `+0x5B8` extents into `+0x16C`/`+0x170`, sets `+0x52C = 2`, ORs
/// `0x900000` into `+0x564` and copies the low byte of `+0x5C4` to `+0x284`.
///
/// # Safety
/// `object` and the child record must be writable.
///
/// # Confidence
/// high - every store, mask and call is literal.
pub unsafe fn da_ice_initialize_state_carry(object: usize) {
    let child = da_ice_get_manager(object) as usize;
    SIceChildS::at(child as usize).set_active_2c(1);
    SIceChildS::at(child as usize).set_state_04(SIceChildS::at(child as usize).saved_08());
    // observed: the child is still in r3 for 0x800B8B30.
    platform::call1(W91_FUN_800B8B30, child as u32);
    crate::game::layouts::DaIce::at(object as usize).set_unk_5dc(0);
    crate::platform::in_frame(0x8011_D590, || da_ice_set_carry_bc(object));
    let half = read_f32(R2_5B5C_HALF);
    let one = read_f32(R2_5B68_ONE);
    crate::game::layouts::DActor::at(object as usize).cc().set_unk_2d(9);
    crate::game::layouts::DActor::at(object as usize).cc().set_unk_30(crate::game::layouts::DActor::at(object as usize).cc().unk_30() & 0xFFFF_FFDF);
    crate::game::layouts::DActor::at(object as usize).cc().set_unk_24(one + half * crate::game::layouts::DaIce::at(object as usize).unk_5b4());
    crate::game::layouts::DActor::at(object as usize).cc().set_unk_28(one + half * crate::game::layouts::DaIce::at(object as usize).unk_5b8());
    crate::game::layouts::DaIce::at(object as usize).set_unk_52c(2);
    crate::game::layouts::DaIce::at(object as usize).set_unk_564(crate::game::layouts::DaIce::at(object as usize).unk_564() | 0x0090_0000);
    DaIce::at(object).set_unk_284(crate::game::layouts::DaIce::at(object as usize).unk_5c4() as u8);
}

/// Chooses the three-way contact mode and runs the attack/hit ladder.
///
/// # Original
/// - Ghidra: `FUN_801214A0` at `0x801214A0` (604 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801214a0_FUN_801214a0.c`
///
/// # Arguments
/// * `object` - fall/contact actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves the `+0x5C4` player, writes the `+0x1E7`/`+0x2D1`/`+0x53D` mode
/// bytes, may post `0x803759F8`, rewrites `+0x348`/`+0x38D` and `+0x114`,
/// probes `+0xB4`, races the `+0xEC` timer against `3.0`, tests the
/// `0x80056CF0` input `0x46`, and may call `0x8011EB00` or post `0x80375A38`.
///
/// # Safety
/// `object`, the resolved player and the height-field handle must be live.
///
/// observed: both materialised side words in this body come from the
/// `fcmpo` + `cror 2,1,2` (`GT|EQ`) + `mfcr`/`rlwinm 3,31,31` + `cntlzw`
/// idiom, which answers `1` for a negative operand **and for an unordered
/// one**.  The `+0xB4` mode select and the `+0xC4` player side are therefore
/// written as `!(v >= 0.0)` rather than `v < 0.0`, so a NaN input keeps the
/// console's `1` (wave 227).
///
/// # Confidence
/// medium - all stores and calls are literal; the inverted
/// `countLeadingZeros` test is rendered as `height < 0`, and the mode values
/// `1..3` are inferred from the neighbouring handlers.
pub unsafe fn da_ice_execute_state_carry(object: usize) {
    let player = platform::call1(FUN_8005F900, crate::game::layouts::DaIce::at(object as usize).unk_5c4()) as usize;
    let mut mode = 3u8;
    if platform::call1(W91_FUN_8011EC10, object as u32) != 0 {
        mode = if !(crate::game::layouts::DBaseActor::at(object as usize).pos().z() >= 0.0) { 2 } else { 1 };
    }
    crate::game::layouts::DActor::at(object as usize).cc().set_unk_9f(mode);
    crate::game::layouts::DActor::at(object as usize).bc().set_unk_e5(mode);
    crate::game::layouts::DaIce::at(object as usize).set_unk_53d(mode);
    if (crate::game::layouts::DActor::at(object as usize).unk_12c() & 1) != 0 {
        crate::game::layouts::DActor::at(object as usize).set_facing(crate::game::layouts::DActor::at(object as usize).unk_130());
        crate::game::layouts::DBaseActor::at(object as usize).set_gravity(read_f32(R2_5AC0_NEG0_1875));
        crate::game::layouts::DActor::at(object as usize).set_owner_player((crate::game::layouts::DaIce::at(object as usize).unk_5c4() as u8) as i8);
        vcall1(object + DActorState::OFFSET_STATE_MGR, 0x18, DATA_803759F8 as u32);
        return;
    }
    // observed 0x8012154C..0x8012156C: all three words are copied before the calls.
    let height = DBaseActor::at(player as usize).pos_change().x();
    let change_y = DBaseActor::at(player as usize).pos_change().y();
    let change_z = DBaseActor::at(player as usize).pos_change().z();
    let side = (!(height >= 0.0)) as u32;
    let _ = platform::call1(FUN_80162590, object as u32);
    let _ = da_ice_get_manager(object);
    let mut blocked = platform::call2(FUN_80056CF0, player as u32, 0x46);
    if blocked != 0 || change_y > 0.0 {
        crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(read_f32(R2_5B08_THREE));
        let on_ground = platform::call2(FUN_8006EF40, (object + DActor::OFFSET_BC) as u32, 0);
        crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(read_f32(R2_5B54_ZERO));
        if on_ground != 0 {
            crate::game::layouts::DActor::at(object as usize).set_facing((side ^ 1) as u8);
            crate::platform::in_frame(0x8011_EB00, || da_ice_break_req(object, side as u8, crate::game::layouts::DaIce::at(object as usize).unk_5c4()));
            return;
        }
        let mut contact = crate::platform::GuestLocal::<u32>::new( 0u32);
        let hit = platform::call2(
            FUN_8011EE80,
            object as u32,
            ((contact.as_mut_ptr() as *mut u32)) as u32,
        );
        if hit != 0 && *contact != 0 {
            crate::platform::in_frame(0x8011_EB00, || da_ice_break_req(object, side as u8, crate::game::layouts::DaIce::at(object as usize).unk_5c4()));
            return;
        }
    }
    blocked = platform::call2(FUN_80056CF0, player as u32, 0x46);
    if blocked == 0 {
        let mut probe = crate::platform::GuestLocal::new( [0f32; 4]);
        probe[0] = height;
        probe[1] = change_y;
        // observed 0x80121568: the third staged word is player+0xCC.
        probe[2] = change_z;
        let state = platform::call2(
            FUN_8006FA40,
            (object + DActor::OFFSET_BC) as u32,
            probe.as_mut_ptr() as u32,
        );
        if state == 0 {
            let mut contact = crate::platform::GuestLocal::<u32>::new( 0u32);
            let hit = platform::call3(
                FUN_8011EFE0,
                object as u32,
                side,
                ((contact.as_mut_ptr() as *mut u32)) as u32,
            );
            if hit != 0 && *contact != 0 {
                crate::game::layouts::DActor::at(object as usize).set_facing((side ^ 1) as u8);
                crate::game::layouts::DActor::at(object as usize).set_owner_player((crate::game::layouts::DaIce::at(object as usize).unk_5c4() as u8) as i8);
                vcall1(object + DActorState::OFFSET_STATE_MGR, 0x18, W91_DATA_80375A38 as u32);
            }
        } else {
            crate::game::layouts::DActor::at(object as usize).set_facing((side ^ 1) as u8);
            crate::game::layouts::DActor::at(object as usize).set_owner_player((crate::game::layouts::DaIce::at(object as usize).unk_5c4() as u8) as i8);
            vcall1(object + DActorState::OFFSET_STATE_MGR, 0x18, W91_DATA_80375A38 as u32);
        }
    }
}

/// Clears the child and selects the hidden/blank event state.
///
/// # Original
/// - Ghidra: `FUN_80121760` at `0x80121760` (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80121760_FUN_80121760.c`
///
/// # Arguments
/// * `object` - fall/contact actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears the child's `+0x2C`, copies `+0x08` to `+0x04`, calls `0x800B8B30`,
/// and writes byte `0` at `+0x175` and `0xFF` at `+0x38D`.
///
/// # Safety
/// `object` and the child record must be writable.
///
/// # Confidence
/// high - every store and the call are literal.
pub unsafe fn da_ice_finalize_state_drop(object: usize) {
    let child = da_ice_get_manager(object) as usize;
    SIceChildS::at(child as usize).set_active_2c(0);
    SIceChildS::at(child as usize).set_state_04(SIceChildS::at(child as usize).saved_08());
    // observed: the child is still in r3 for 0x800B8B30.
    platform::call1(W91_FUN_800B8B30, child as u32);
    crate::game::layouts::DActor::at(object as usize).cc().set_unk_2d(0);
    crate::game::layouts::DActor::at(object as usize).set_owner_player((0xFF as u8) as i8);
}

/// Ground-follow landing handler: drop, bounce or knock-back.
///
/// # Original
/// - Ghidra: `FUN_801217C0` at `0x801217C0` (456 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801217c0_FUN_801217c0.c`
///
/// # Arguments
/// * `object` - fall/contact actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the transform start/update pair, the `+0x5C4` player resolve and the
/// ground probe at `+0xB0 + 0.2 * +0x5B8`. Probe `1` installs the `0x8011EA00`
/// callback and posts `0x80375938`; probe `3` spawns the magma-wave effect;
/// probe `4` posts the hit sound; the default path flips `+0x348`/`+0xE8` or
/// calls `0x8011EB00`.
///
/// # Safety
/// `object`, the player and the height-field handle must be live.
///
/// # Confidence
/// medium - every branch is literal; the `+0x184` store is a code pointer and
/// the two probe meanings are inferred from the sibling handlers.
pub unsafe fn da_ice_execute_state_drop(object: usize) {
    // observed 0x801217D8: `r3` is still the object.
    platform::call1(FUN_8006CDE0, object as u32);
    platform::call1(FUN_8006CD40, object as u32);
    platform::call1(FUN_80162590, object as u32);
    let child = da_ice_get_manager(object) as usize;
    let mut ground = crate::platform::GuestLocal::new( read_f32(R2_5B54_ZERO));
    let probe = call_f64_f64_u32_u32_ret(
        FUN_80075270,
        crate::game::layouts::DBaseActor::at(object as usize).pos().x() as f64,
        (crate::game::layouts::DBaseActor::at(object as usize).pos().y() + read_f32(W91_R2_5A54_0_2) * crate::game::layouts::DaIce::at(object as usize).unk_5b8()) as f64,
        crate::game::layouts::DActor::at(object as usize).layer() as u32,
        ((ground.as_mut_ptr() as *mut f32)) as u32,
    );
    if probe == 1 {
        crate::game::layouts::DActor::at(object as usize).cc().set_unk_3c(W91_FUN_8011EA00 as u32);
        crate::game::layouts::DActor::at(object as usize).cc().set_unk_2d(0);
        SIceChildS::at(child as usize).set_done_14(1);
        // observed 0x80121860..0x80121868 (and 0x80121B8C..9C): three stores, the
        // third from `0x8012183C lfs -0x5AC4(r2)` = 0x8042D5BC = 6500.0.
        let point = crate::platform::GuestLocal::new( [
            crate::game::layouts::DBaseActor::at(object as usize).pos().x().to_bits(),
            ground.to_bits(),
            platform::read_f32(W102_R2_5AC4).to_bits(),
        ]);
        let _ = w91_vcall_f64_u32_u32(
            object + DaIce::OFFSET_VPTR,
            0xC8,
            read_f32(R2_5B68_ONE) as f64,
            object as u32,
            point.as_ptr() as u32,
        );
        vcall1(object + DActorState::OFFSET_STATE_MGR, 0x18, W91_DATA_80375938 as u32);
    } else if probe == 3 {
        platform::call1(FUN_8008C380, (object + DActor::OFFSET_CC) as u32);
        wm_magma_wave_effect(object);
        SIceChildS::at(child as usize).set_done_14(1);
        vcall1(object + DActorState::OFFSET_STATE_MGR, 0x18, DATA_80375978 as u32);
    } else if probe == 4 {
        platform::call1(FUN_8008C380, (object + DActor::OFFSET_CC) as u32);
        crate::platform::in_frame(0x8011_F520, || da_ice_poison_effect(object));
        SIceChildS::at(child as usize).set_done_14(1);
        vcall1(object + DActorState::OFFSET_STATE_MGR, 0x18, DATA_80375978 as u32);
    } else if platform::call1(FUN_80072BC0, (object + DActor::OFFSET_BC) as u32) == 0 {
        if platform::call2(FUN_8006FA40, (object + DActor::OFFSET_BC) as u32, 0) != 0 {
            crate::game::layouts::DActor::at(object as usize).set_facing(crate::game::layouts::DActor::at(object as usize).facing() ^ 1);
            crate::game::layouts::DBaseActor::at(object as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(object as usize).speed().x());
        }
    } else {
        crate::platform::in_frame(0x8011_EB00, || da_ice_break_req(
            object,
            crate::game::layouts::DActor::at(object as usize).facing() ^ 1,
            0xFFFF_FFFF,
        ));
    }
}

/// Second landing variant with an extra sound pair and a scene-rail clamp.
///
/// # Original
/// - Ghidra: `FUN_80121B00` at `0x80121B00` (584 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80121b00_FUN_80121b00.c`
///
/// # Arguments
/// * `object` - fall/contact actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the updates and ground probe, the `0x8011EA00` callback path, the
/// magma-wave/hit probes, posts `0x26F`/`0x26D` from the `r13 - 0x5920` sound
/// manager, and clamps `+0xAC` to the `0x80082240` scene rail with the
/// `64.0` margin before calling `0x80162510`.
///
/// # Safety
/// `object`, the player, the scene and the height-field handle must be live.
///
/// # Confidence
/// medium - the branch structure and every call are literal; the `r13`
/// globals are resolved as the sound manager and scene pointer.
pub unsafe fn da_ice_execute_state_throw(object: usize) {
    // observed 0x80121B20: `r3` is still the object for 0x8006CD90.
    platform::call1(FUN_8006CD90, object as u32);
    platform::call1(FUN_8006CDE0, object as u32);
    platform::call1(FUN_8006CD40, object as u32);
    let player = platform::call1(FUN_80162590, object as u32);
    let _child = da_ice_get_manager(object) as usize;
    let mut ground = crate::platform::GuestLocal::new( read_f32(R2_5B54_ZERO));
    let probe = call_f64_f64_u32_u32_ret(
        FUN_80075270,
        crate::game::layouts::DBaseActor::at(object as usize).pos().x() as f64,
        (crate::game::layouts::DBaseActor::at(object as usize).pos().y() + read_f32(W91_R2_5A54_0_2) * crate::game::layouts::DaIce::at(object as usize).unk_5b8()) as f64,
        crate::game::layouts::DActor::at(object as usize).layer() as u32,
        ((ground.as_mut_ptr() as *mut f32)) as u32,
    );
    if probe == 1 {
        // observed 0x80121860..0x80121868 (and 0x80121B8C..9C): three stores, the
        // third from `0x8012183C lfs -0x5AC4(r2)` = 0x8042D5BC = 6500.0.
        let point = crate::platform::GuestLocal::new( [
            crate::game::layouts::DBaseActor::at(object as usize).pos().x().to_bits(),
            ground.to_bits(),
            platform::read_f32(W102_R2_5AC4).to_bits(),
        ]);
        let _ = w91_vcall_f64_u32_u32(
            object + DaIce::OFFSET_VPTR,
            0xC8,
            read_f32(R2_5B68_ONE) as f64,
            object as u32,
            point.as_ptr() as u32,
        );
        vcall1(object + DActorState::OFFSET_STATE_MGR, 0x18, W91_DATA_80375938 as u32);
    } else if probe == 3 {
        platform::call1(FUN_8008C380, (object + DActor::OFFSET_CC) as u32);
        wm_magma_wave_effect(object);
        vcall1(object + DActorState::OFFSET_STATE_MGR, 0x18, DATA_80375978 as u32);
    } else if probe == 4 {
        platform::call1(FUN_8008C380, (object + DActor::OFFSET_CC) as u32);
        crate::platform::in_frame(0x8011_F520, || da_ice_poison_effect(object));
        vcall1(object + DActorState::OFFSET_STATE_MGR, 0x18, DATA_80375978 as u32);
    } else {
        let state = platform::call1(FUN_80070CB0, (object + DActor::OFFSET_BC) as u32);
        let airborne = platform::call1(FUN_80072BC0, (object + DActor::OFFSET_BC) as u32);
        if airborne != 0 {
            if state == 0 {
                let sound = platform::read_u32(SDA_5920_WORD);
                let mut record_a = crate::platform::GuestLocal::new( [0u32; 4]);
                platform::call2(
                    FUN_8006A4B0,
                    record_a.as_mut_ptr() as u32,
                    (object + DBaseActor::OFFSET_POS) as u32,
                );
                platform::call4(
                    FUN_80198C30,
                    sound,
                    0x26F,
                    record_a.as_ptr() as u32,
                    0,
                );
            }
            crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(read_f32(R2_5B54_ZERO));
            let tag = FBase::at(object).id();
            let sound = platform::read_u32(SDA_5920_WORD);
            let mut record_b = crate::platform::GuestLocal::new( [0u32; 4]);
            platform::call2(
                FUN_8006A4B0,
                record_b.as_mut_ptr() as u32,
                (object + DBaseActor::OFFSET_POS) as u32,
            );
            platform::call5(
                W91_FUN_80199390,
                sound,
                0x26D,
                tag,
                record_b.as_ptr() as u32,
                0,
            );
        }
        if platform::call2(FUN_8006FA40, (object + DActor::OFFSET_BC) as u32, 0) != 0 {
            crate::platform::in_frame(0x8011_EB00, || da_ice_break_req(
                object,
                crate::game::layouts::DActor::at(object as usize).facing() ^ 1,
                (crate::game::layouts::DActor::at(object as usize).owner_player() as u8) as i8 as i32 as u32,
            ));
        }
        let scene = platform::read_u32(SDA_5880_PTR) as usize;
        let rail = call_f64_u32_f32(
            FUN_80082240,
            crate::game::layouts::DBaseActor::at(object as usize).pos().x() as f64,
            scene as u32,
        ) as f32;
        // observed 0x80121CFC/0x80121D0C/0x80121D14: `fsubs`/`fadds`, single precision.
        let position = crate::game::layouts::DBaseActor::at(object as usize).pos().x();
        let margin = read_f32(W91_R2_5A14_64);
        let far = margin + (rail + DBg::at(scene as usize).unk_40());
        if position < rail - margin || far < position {
            platform::call1(FUN_80162510, player);
        }
    }
}

/// Releases the attach chain and clears the `+0x460` list.
///
/// # Original
/// - Ghidra: `FUN_80121D50` at `0x80121D50` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80121d50_FUN_80121d50.c`
///
/// # Arguments
/// * `object` - actor whose `+0x460` list is cleared.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8011DF90(object)` and `0x8007F950(+0x460)`.
///
/// # Safety
/// `object` and its list must be live.
///
/// # Confidence
/// medium - both calls are literal; the export prints `0x8011DF90` without
/// arguments, so the actor is supplied from the caller.
pub unsafe fn da_ice_initialize_state_melt_normal(object: usize) {
    crate::platform::in_frame(0x8011_DF90, || da_ice_melt_effect(object));
    platform::call1(FUN_8007F950, (object + DaIce::OFFSET_UNK_460) as u32);
}

/// Initialises the ice object's placement state and name component.
///
/// Runs [`da_ice_create_mdl`] then [`da_ice_calc_mdl`], clears the `+0xDC` triple, copies
/// the current position into `+0x590`, latches the two status bits into
/// `+0x608` and offset `+0x614`, and posts the name selected by `+0x614`
/// through the `+0x394` component.
///
/// # Original
/// - Ghidra: `FUN_8011B770` at `0x8011B770` (640 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011b770_FUN_8011b770.c`
///
/// # Arguments
/// * `object` - ice map object.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Calls `0x8011B9F0`, `0x80167B60`, `0x80169F80`, `0x80162590`, `0x8011BE70`,
/// `0x80075270`, [`wm_magma_wave_effect`] and one `+0x394` vtable slot.
///
/// # Safety
/// `object`, its `+0x394` component and the player returned by `0x80162590`
/// must be live.
///
/// # Confidence
/// medium - the state ladder and stores are literal; the `+0x614` case roles are
/// inferred from the four name records and the `0x80075270` range test.
pub unsafe fn da_ice_create(object: usize) -> u32 {
    let f_base = FBase::at(object);
    crate::platform::in_frame(0x8011_B9F0, || da_ice_create_mdl(object));
    let one = platform::read_u32(R2_5B68_ONE);
    crate::game::layouts::DBaseActor::at(object as usize).scale().set_x(f32::from_bits(one));
    crate::game::layouts::DBaseActor::at(object as usize).scale().set_y(f32::from_bits(one));
    crate::game::layouts::DBaseActor::at(object as usize).scale().set_z(f32::from_bits(one));
    crate::game::layouts::DaIce::at(object as usize).set_unk_590(crate::game::layouts::DBaseActor::at(object as usize).pos().x().to_bits());
    crate::game::layouts::DaIce::at(object as usize).set_unk_594(crate::game::layouts::DBaseActor::at(object as usize).pos().y().to_bits());
    crate::game::layouts::DaIce::at(object as usize).set_unk_598(crate::game::layouts::DBaseActor::at(object as usize).pos().z().to_bits());
    crate::game::layouts::DaIce::at(object as usize).set_unk_614((f_base.params() >> 0x18) & 0xF);
    if (f_base.params() >> 8) & 1 == 0 {
        crate::game::layouts::DaIce::at(object as usize).set_unk_608(crate::game::layouts::DaIce::at(object as usize).unk_608() | 1);
    }
    if (f_base.params() >> 0xC) & 1 == 0 {
        crate::game::layouts::DaIce::at(object as usize).set_unk_608(crate::game::layouts::DaIce::at(object as usize).unk_608() | 2);
    }
    crate::game::layouts::DBaseActor::at(object as usize).speed_target().set_y(f32::from_bits(platform::read_u32(W94_R2_5B64_NEG6)));
    platform::call3(W89_FUN_80167B60, (object + DaIce::OFFSET_UNK_434) as u32, 0, 0);
    let place = crate::platform::guest_fn!(W89_FUN_80169F80, fn(f64, u32, u32));
    place(
        read_f32(R2_5B68_ONE) as f64,
        (object + DaIce::OFFSET_UNK_3F0) as u32,
        (object + DaIce::OFFSET_UNK_434) as u32,
    );
    let owner = platform::call1(FUN_80162590, object as u32) as usize;
    crate::game::layouts::DaIce::at(object as usize).set_unk_584(DBaseActor::at(owner as usize).pos().x() - crate::game::layouts::DBaseActor::at(object as usize).pos().x());
    crate::game::layouts::DaIce::at(object as usize).set_unk_588(DBaseActor::at(owner as usize).pos().y() - crate::game::layouts::DBaseActor::at(object as usize).pos().y());
    crate::game::layouts::DaIce::at(object as usize).set_unk_58c(DBaseActor::at(owner as usize).pos().z() - crate::game::layouts::DBaseActor::at(object as usize).pos().z());
    crate::game::layouts::DaIce::at(object as usize).set_unk_61c((owner + 0x484) as u32);
    crate::platform::in_frame(0x8011_BE70, || da_ice_calc_mdl(object));
    crate::game::layouts::DaIce::at(object as usize).set_unk_600((2) as i32);
    crate::game::layouts::DaIce::at(object as usize).set_unk_5ec(0);
    crate::game::layouts::DaIce::at(object as usize).set_unk_610(crate::game::layouts::DBaseActor::at(object as usize).pos().x());
    match crate::game::layouts::DaIce::at(object as usize).unk_614() {
        1 | 6 => {
            let _ = vcall1(object + DActorState::OFFSET_STATE_MGR, 0x18, DATA_803755F8 as u32);
        }
        2 => {
            let _ = vcall1(object + DActorState::OFFSET_STATE_MGR, 0x18, DATA_80375878 as u32);
        }
        3 => {
            let _ = vcall1(object + DActorState::OFFSET_STATE_MGR, 0x18, DATA_803758B8 as u32);
        }
        4 | 5 => {
            crate::game::layouts::DaIce::at(object as usize).set_unk_5ec(1);
            let mode = call_f64_f64_u32_u32_ret(
                FUN_80075270,
                crate::game::layouts::DBaseActor::at(object as usize).pos().x() as f64,
                crate::game::layouts::DBaseActor::at(object as usize).pos().y() as f64,
                crate::game::layouts::DActor::at(object as usize).layer() as u32,
                0,
            );
            if mode.wrapping_sub(3) < 2 {
                wm_magma_wave_effect(object);
                crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(f32::from_bits(platform::read_u32(R2_5B60_NEG12)));
                let _ = vcall1(object + DActorState::OFFSET_STATE_MGR, 0x18, DATA_80375978 as u32);
            } else {
                let _ = vcall1(object + DActorState::OFFSET_STATE_MGR, 0x18, W94_DATA_803756B8 as u32);
            }
        }
        7 => {
            let _ = vcall1(object + DActorState::OFFSET_STATE_MGR, 0x18, W94_DATA_80375638 as u32);
        }
        8 => {
            let _ = vcall1(object + DActorState::OFFSET_STATE_MGR, 0x18, DATA_80375678 as u32);
        }
        _ => {
            let _ = vcall1(object + DActorState::OFFSET_STATE_MGR, 0x18, DATA_803758F8 as u32);
        }
    }
    crate::game::layouts::DaIce::at(object as usize).set_unk_5a8(crate::game::layouts::DBaseActor::at(object as usize).pos().x().to_bits());
    crate::game::layouts::DaIce::at(object as usize).set_unk_5ac(crate::game::layouts::DBaseActor::at(object as usize).pos().y().to_bits());
    crate::game::layouts::DaIce::at(object as usize).set_unk_5b0(crate::game::layouts::DBaseActor::at(object as usize).pos().z().to_bits());
    1
}

/// Binds the second ice archive/model/layout variant into an object.
///
/// Same sequence as [`da_enemy_ice_create_mdl`] but with the `0x80323F70`/`0x80323F88`
/// `ice_A1` tables, a `0x24` record size and the `r13 - 0x6328` variant table.
///
/// # Original
/// - Ghidra: `FUN_8011B9F0` at `0x8011B9F0` (308 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011b9f0_FUN_8011b9f0.c`
///
/// # Arguments
/// * `object` - ice map object; `+0x04` nibble selects the `ice_A1` variant.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800690C0`, `0x800DF180`, `0x80239E30`, `0x80169D90`,
/// `0x80064BF0`, `0x8016A2A0`, `0x8023A270`, `0x80167420`, `0x80167800` and
/// `0x8016A8E0`.
///
/// # Safety
/// `object` must be live and the archive loader record must be initialised.
///
/// # Confidence
/// medium - every call and store is literal; the `0x24` record size and the two
/// `ice_A1` tables come from the export and `main.elf` strings.
pub unsafe fn da_ice_create_mdl(object: usize) {
    let index = FBase::at(object).params() as usize & 0xF;
    platform::call5(
        W94_FUN_800690C0,
        (object + DaIce::OFFSET_UNK_3D0) as u32,
        0xFFFF_FFFF,
        platform::read_u32(W89_DATA_80377C48 as usize),
        0,
        0x20,
    );
    let loader = platform::read_u32(W89_SDA_5648) as usize;
    let archive = platform::call3(
        W89_FUN_800DF180,
        (loader + 4) as u32,
        W94_SDA_6328_TABLE as u32,
        W94_ICE_80323FA0 as u32,
    );
    crate::game::layouts::DaIce::at(object as usize).set_unk_3ec(archive);
    let model = platform::call2(
        W94_FUN_80239E30,
        (object + DaIce::OFFSET_UNK_3EC) as u32,
        crate::game::layouts::GlbW94IceAt80323f70::at(W94_ICE_80323F70 as usize).unk_0(index),
    );
    let mut model_word = crate::platform::GuestLocal::new( model);
    platform::call6(
        W94_FUN_80169D90,
        (object + DaIce::OFFSET_UNK_3F0) as u32,
        ((model_word.as_mut_ptr() as *mut u32)) as u32,
        (object + DaIce::OFFSET_UNK_3D0) as u32,
        0x24,
        1,
        0,
    );
    platform::call1(W94_FUN_80064BF0, (object + DaIce::OFFSET_UNK_3F0) as u32);
    platform::call3(W94_FUN_8016A2A0, (object + DaIce::OFFSET_UNK_3F0) as u32, 0x7F, 0x80);
    let layout = platform::call2(
        W94_FUN_8023A270,
        (object + DaIce::OFFSET_UNK_3EC) as u32,
        crate::game::layouts::GlbW94IceAt80323f88::at(W94_ICE_80323F88 as usize).unk_0(index),
    );
    crate::game::layouts::DaIce::at(object as usize).set_unk_430(layout);
    let mut layout_word = crate::platform::GuestLocal::new( layout);
    platform::call6(
        W94_FUN_80167420,
        (object + DaIce::OFFSET_UNK_434) as u32,
        ((model_word.as_mut_ptr() as *mut u32)) as u32,
        ((layout_word.as_mut_ptr() as *mut u32)) as u32,
        (object + DaIce::OFFSET_UNK_3D0) as u32,
        0,
        1,
    );
    let mut bound = crate::platform::GuestLocal::new( crate::game::layouts::DaIce::at(object as usize).unk_430());
    platform::call5(
        W94_FUN_80167800,
        (object + DaIce::OFFSET_UNK_434) as u32,
        (object + DaIce::OFFSET_UNK_3F0) as u32,
        ((bound.as_mut_ptr() as *mut u32)) as u32,
        0,
        0,
    );
    platform::call1(W94_FUN_8016A8E0, (object + DaIce::OFFSET_UNK_3D0) as u32);
}

/// Rebuilds the `+0x7C` layout from the `+0x59C`/`+0x100` pairs.
///
/// Copies the three `+0x59C` floats and the three `+0x100` halfwords into one
/// scratch record, builds the orientation matrix, applies the two
/// `+0x5B8`-scaled half-height offsets, then binds the layout to `+0x3F0` and
/// `+0xDC`.
///
/// # Original
/// - Ghidra: `FUN_8011BE70` at `0x8011BE70` (308 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011be70_FUN_8011be70.c`
///
/// # Arguments
/// * `object` - ice map object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80064AF0`, `0x801C0BD0` twice, `0x801C0540` twice, `0x8016EDD0`,
/// `0x8016ECB0`, `0x8016EEF0`, `0x8016A170`, `0x8016A150` and `0x8016A1A0`.
///
/// # Safety
/// `object` and its `+0x7C` layout/`+0x3F0` model must be live.
///
/// # Confidence
/// medium - the sequence and constants are literal; the two matrix buffers are
/// modelled as 64-byte scratch records, which is larger than the export's
/// printed extents.
pub unsafe fn da_ice_calc_mdl(object: usize) {
    let ice = DaIce::at(object);
    let base_actor = DBaseActor::at(object);
    let mut angles = crate::platform::GuestLocal::new( [0f32; 3]);
    angles[0] = ice.unk_59c();
    angles[1] = ice.unk_5a0();
    angles[2] = ice.unk_5a4();
    let mut halfwords = crate::platform::GuestLocal::new( [0u16; 3]);
    halfwords[0] = (base_actor.angle().x() as u16);
    halfwords[1] = (base_actor.angle().y() as u16);
    halfwords[2] = (base_actor.angle().z() as u16);
    platform::call3(
        FUN_80064AF0,
        angles.as_mut_ptr() as u32,
        halfwords.as_mut_ptr() as u32,
        1,
    );
    call_f64_f64_f64_u32(
        FUN_801C0BD0,
        angles[0] as f64,
        angles[1] as f64,
        angles[2] as f64,
        (object + DBaseActor::OFFSET_MATRIX) as u32,
    );
    let mut word = crate::platform::GuestLocal::new( [halfwords[1]]);
    platform::call2(
        FUN_8016EDD0,
        (object + DBaseActor::OFFSET_MATRIX) as u32,
        word.as_mut_ptr() as u32,
    );
    let mut first = crate::platform::GuestLocal::new( [halfwords[0]]);
    platform::call2(
        FUN_8016ECB0,
        (object + DBaseActor::OFFSET_MATRIX) as u32,
        first.as_mut_ptr() as u32,
    );
    let zero = read_f32(R2_5B54_ZERO) as f64;
    let mut scale_a = crate::platform::GuestLocal::new( [0u8; 64]);
    call_f64_f64_f64_u32(
        FUN_801C0BD0,
        zero,
        (read_f32(R2_5B5C_HALF) * ice.unk_5b8()) as f64,
        zero,
        scale_a.as_mut_ptr() as u32,
    );
    platform::call3(
        FUN_801C0540,
        (object + DBaseActor::OFFSET_MATRIX) as u32,
        scale_a.as_ptr() as u32,
        (object + DBaseActor::OFFSET_MATRIX) as u32,
    );
    let mut last = crate::platform::GuestLocal::new( [halfwords[2]]);
    platform::call2(
        FUN_8016EEF0,
        (object + DBaseActor::OFFSET_MATRIX) as u32,
        last.as_mut_ptr() as u32,
    );
    let mut scale_b = crate::platform::GuestLocal::new( [0u8; 64]);
    call_f64_f64_f64_u32(
        FUN_801C0BD0,
        zero,
        (read_f32(R2_5B50_NEG_HALF) * ice.unk_5b8()) as f64,
        zero,
        scale_b.as_mut_ptr() as u32,
    );
    platform::call3(
        FUN_801C0540,
        (object + DBaseActor::OFFSET_MATRIX) as u32,
        scale_b.as_ptr() as u32,
        (object + DBaseActor::OFFSET_MATRIX) as u32,
    );
    platform::call2(FUN_8016A170, (object + DaIce::OFFSET_UNK_3F0) as u32, (object + DBaseActor::OFFSET_MATRIX) as u32);
    platform::call2(FUN_8016A150, (object + DaIce::OFFSET_UNK_3F0) as u32, (object + DBaseActor::OFFSET_SCALE) as u32);
    platform::call2(FUN_8016A1A0, (object + DaIce::OFFSET_UNK_3F0) as u32, 0);
}

/// Aligns the tile's height to the ground under one of the two name records.
///
/// When the `+0x394` component reports `0x803758F8` (or, in the second branch,
/// `0x803758B8`), runs the `0x8011CA90` ground probe and moves `+0xB0` up by
/// `1.0f` plus the probe result, then sets `+0xBC` to `+0xB0 + 8.0f`.
///
/// # Original
/// - Ghidra: `FUN_8011C190` at `0x8011C190` (284 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011c190_FUN_8011C190.c`
///
/// # Arguments
/// * `object` - course-background tile object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls vtable slots `+0x28`/`+0x14` and the raw-address record `0x8011CA90`;
/// writes `+0xB0` and `+0xBC`.
///
/// # Safety
/// The `+0x394` component and its name target must be live.
///
/// # Confidence
/// medium - the two name gates and the arithmetic are literal; `0x8011CA90` is
/// a GQR-reconstruction record skipped in wave 89, called here by address.
pub unsafe fn da_ice_init_pos(object: usize) {
    let base_actor = DBaseActor::at(object);
    let probe = crate::platform::guest_fn!(W94_FUN_8011CA90, fn(usize, *mut f32) -> u32);
    let component = vcall0(object + DActorState::OFFSET_STATE_MGR, 0x28) as usize;
    if vcall1(component, 0x14, DATA_803758F8 as u32) != 0 {
        let mut value = crate::platform::GuestLocal::new(read_f32(W89_R2_5B54_ZERO));
        if probe(object, value.as_mut_ptr()) != 0 {
            base_actor.pos().set_y(read_f32(R2_5B68_ONE) + *value);
        }
        base_actor.prev_pos().set_y(read_f32(R2_5B4C_EIGHT) + base_actor.pos().y());
    } else {
        let component = vcall0(object + DActorState::OFFSET_STATE_MGR, 0x28) as usize;
        if vcall1(component, 0x14, DATA_803758B8 as u32) != 0 {
            let mut value = crate::platform::GuestLocal::new(read_f32(W89_R2_5B54_ZERO));
            if probe(object, value.as_mut_ptr()) != 0 {
                base_actor.pos().set_y(read_f32(R2_5B68_ONE) + *value);
            }
            base_actor.prev_pos().set_y(read_f32(R2_5B4C_EIGHT) + base_actor.pos().y());
        }
    }
}

/// Decides whether the tile may be placed on its current ground.
///
/// Rejects positions below the third `0x8011DCE0` record, accepts the special
/// `0x143` ground, and otherwise accepts a probe within `2.0f` of the tile's
/// `+0xB0` when the tile carries one of the three accepted names and the
/// `+0x1EC` collision query is non-zero.
///
/// # Original
/// - Ghidra: `FUN_8011CEB0` at `0x8011CEB0` (408 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011ceb0_FUN_8011ceb0.c`
///
/// # Arguments
/// * `object` - tile object.
///
/// # Returns
/// `1` when the tile may stay, `0` otherwise.
///
/// # Side effects
/// Calls `0x8011DCE0`, `0x80162590`, `0x800757B0` and `0x80070CB0`, plus the
/// `+0x394` name slots.
///
/// # Safety
/// The child record, the `+0x394` component and the player record must be live.
///
/// # Confidence
/// medium - the ladder and constants are literal; the three name records and the
/// `+0x143` ground id are taken directly from the export.
pub unsafe fn da_ice_is_quake_damage(object: usize) -> u32 {
    let base_actor = DBaseActor::at(object);
    let child = da_ice_get_manager(object) as usize;
    if crate::game::layouts::RecDaIceIsQuakeDamageChild::at(child as usize).state_04() < 3 {
        return 0;
    }
    let component = vcall0(object + DActorState::OFFSET_STATE_MGR, 0x28) as usize;
    if vcall1(component, 0x14, DATA_803755F8 as u32) != 0 {
        let player = platform::call1(FUN_80162590, object as u32) as usize;
        if FBase::at(player as usize).profile_name() == 0x143 {
            return 1;
        }
        let mut probe = crate::platform::GuestLocal::new( [0f32; 3]);
        probe[0] = base_actor.pos().x();
        probe[1] = base_actor.pos().y() - read_f32(R2_5B68_ONE);
        probe[2] = base_actor.pos().z();
        let mut ground = crate::platform::GuestLocal::new( read_f32(W89_R2_5B54_ZERO));
        let hit = platform::call5(
            FUN_800757B0,
            probe.as_ptr() as u32,
            ((ground.as_mut_ptr() as *mut f32)) as u32,
            DActor::at(object).layer() as u32,
            1,
            0xFFFF_FFFF,
        );
        if hit != 0 && probe[1] - read_f32(W94_R2_5B58_TWO) < *ground {
            return 1;
        }
    }
    let component = vcall0(object + DActorState::OFFSET_STATE_MGR, 0x28) as usize;
    // observed 0x8011CFD8/0x8011D010: only when both name queries answer zero
    // does the tile reject; either present name reaches 0x8011D014.
    if vcall1(component, 0x14, DATA_803758F8 as u32) == 0 {
        let component = vcall0(object + DActorState::OFFSET_STATE_MGR, 0x28) as usize;
        if vcall1(component, 0x14, DATA_80375678 as u32) == 0 {
            return 0;
        }
    }
    (platform::call1(FUN_80070CB0, (object + DActor::OFFSET_BC) as u32) != 0) as u32
}

/// Finishes the tile by placing it in the active scene slot.
///
/// When status bit `20` is clear, writes the `+0xAC` vector into the
/// `r13 - 0x5770` scene slot, clears its `+0x154` index and posts the
/// `0x800E23C0` sound placement for indices `0..=7`. It then runs
/// [`da_ice_break_req`] with the `0x800B2EE0(2)` id.
///
/// # Original
/// - Ghidra: `FUN_8011D050` at `0x8011D050` (172 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011d050_FUN_8011d050.c`
///
/// # Arguments
/// * `object` - tile object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80162590`, `0x800A7C60`, `0x800A7C00`, `0x800E23C0`,
/// `0x800B2EE0` and [`da_ice_break_req`].
///
/// # Safety
/// The scene slot at `r13 - 0x5770` and the sound bank must be live.
///
/// # Confidence
/// medium - the calls and stores are literal; `0x80162590` is printed without
/// its argument and the tile is passed explicitly.
pub unsafe fn da_ice_quake_damage(object: usize) {
    let _ = platform::call1(FUN_80162590, object as u32);
    if (FBase::at(object).params() >> 0x14) & 1 == 0 {
        let scene = platform::read_u32(SDA_5770_OBJECT) as usize;
        platform::call3(
            W94_FUN_800A7C60,
            scene as u32,
            SCourseLaneMgrS::at(scene as usize).index(),
            (object + DBaseActor::OFFSET_POS) as u32,
        );
        platform::call2(W94_FUN_800A7C00, scene as u32, 0);
        let index = crate::game::layouts::RecDaIceQuakeDamageScene::at(scene as usize).index();
        if index >= 0 {
            if index > 7 {
                platform::call1(W94_FUN_800CE8C0, platform::read_u32(W94_SDA_56D0));
            }
            call_f64_f64_u32_u32_u32(
                W94_FUN_800E23C0,
                read_f32(R2_63F8_ZERO) as f64,
                read_f32(R2_63F4_24) as f64,
                platform::read_u32(SDA_5630_SOUND_BANK),
                object as u32,
                index as u32,
            );
        }
    }
    let flag = platform::call1(FUN_800B2EE0, 2);
    crate::platform::in_frame(0x8011_EB00, || da_ice_break_req(object, flag as u8, 0xFFFF_FFFF));
}

/// Advances the `+0x134` sound slot and posts one placement event.
///
/// Reads the tile's single-character name through the `+0x60` vtable, bumps
/// `+0x134` while the name is below `4`, clamps it to `8`, resolves the channel
/// through `0x8009F710` and posts `0x800E20A0` when the slot is valid.
///
/// # Original
/// - Ghidra: `FUN_8011D100` at `0x8011D100` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011d100_FUN_8011d100.c`
/// - Removed: the `0x802DCD70`/`0x802DCDBC` prologue and epilogue pair
///   (`_savegpr_26`/`_restgpr_26`); the incoming `r3`/`r4` are the owner and
///   flag the export printed as that helper's "return".
///
/// # Arguments
/// * `owner` - background object (incoming `r3`).
/// * `low` - flag passed to [`da_ice_break_req`] (incoming `r4`).
/// * `event` - tile/event object (incoming `r5`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x134`, the player's `+0x38D` name byte and calls `0x8009F710`,
/// `0x800E20A0`, `0x800CE8C0` and [`da_ice_break_req`].
///
/// # Safety
/// `owner`, the player record and the `+0x60` vtable must be live.
///
/// # Confidence
/// medium - the ladder is literal; `low` is the word the export forwarded as
/// the `u8` flag of `0x8011EB00`.
pub unsafe fn da_ice_combobreak_req(owner: u32, low: u32, event: usize) {
    let player = platform::call1(FUN_80162590, owner) as usize;
    let vtable = platform::read_u32(event + DActor::OFFSET_VPTR) as usize;
    let get_name = crate::platform::guest_fn!(
        platform::read_u32(vtable + 0x6C) as usize,
        fn(usize) -> usize
    );
    let name = platform::read_u8(get_name(event)) as i8;
    let mut slot = -1i32;
    if (name as i32 as u32) < 4 {
        let next = crate::game::layouts::RecDaIceCombobreakReqEvent::at(event as usize)
            .unk_134()
            .wrapping_add(1);
        crate::game::layouts::RecDaIceCombobreakReqEvent::at(event as usize).set_unk_134(next);
        if next > 7 {
            DActor::at(event).set_unk_134(8);
        }
        slot = crate::game::layouts::RecDaIceCombobreakReqEvent::at(event as usize).unk_134();
    }
    if slot >= 0 {
        let channel = platform::call2(FUN_8009F710, (player + 0x510) as u32, slot as u32);
        if (channel as i32) >= 8 {
            platform::call1(W94_FUN_800CE8C0, platform::read_u32(W94_SDA_56D0));
        }
        call_f64_f64_u32_u32_u32_u32(
            FUN_800E20A0,
            read_f32(R2_63F8_ZERO) as f64,
            read_f32(R2_63F4_24) as f64,
            platform::read_u32(SDA_5630_SOUND_BANK),
            owner,
            channel,
            name as i32 as u32,
        );
    }
    platform::call3(0x8011_EB00, owner, low, u32::MAX);
    crate::game::layouts::RecDaIceCombobreakReqPlayer::at(player as usize)
        .set_owner_player(name as u8);
}

/// Advances the `+0x134` sound slot through `0x8009F690` and posts the event.
///
/// The variant of [`da_ice_combobreak_req`] that asks `0x8009F690` for the slot instead of
/// incrementing `+0x134`.
///
/// # Original
/// - Ghidra: `FUN_8011D1E0` at `0x8011D1E0` (204 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011d1e0_FUN_8011d1e0.c`
/// - Removed: the `0x802DCD70`/`0x802DCDBC` prologue and epilogue pair
///   (`_savegpr_26`/`_restgpr_26`); the incoming `r3`/`r4` are the owner and
///   flag the export printed as that helper's "return".
///
/// # Arguments
/// * `owner` - background object (incoming `r3`).
/// * `low` - flag passed to [`da_ice_break_req`] (incoming `r4`).
/// * `event` - tile/event object (incoming `r5`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same as [`da_ice_combobreak_req`], with `0x8009F690` supplying the slot.
///
/// # Safety
/// `owner`, the player record and the `+0x60` vtable must be live.
///
/// # Confidence
/// medium - the two call variants share the literal ladder and only the slot
/// source differs.
pub unsafe fn da_ice_plcombobreak_req(owner: u32, low: u32, event: usize) {
    let player = platform::call1(FUN_80162590, owner) as usize;
    let vtable = platform::read_u32(event + DActor::OFFSET_VPTR) as usize;
    let get_name = crate::platform::guest_fn!(
        platform::read_u32(vtable + 0x6C) as usize,
        fn(usize) -> usize
    );
    let name = platform::read_u8(get_name(event)) as i8;
    let mut slot = -1i32;
    if (name as i32 as u32) < 4 {
        slot = platform::call1(FUN_8009F690, event as u32) as i32;
    }
    if slot >= 0 {
        let channel = platform::call2(FUN_8009F710, (player + 0x510) as u32, slot as u32);
        if (channel as i32) >= 8 {
            platform::call1(W94_FUN_800CE8C0, platform::read_u32(W94_SDA_56D0));
        }
        call_f64_f64_u32_u32_u32_u32(
            FUN_800E20A0,
            read_f32(R2_63F8_ZERO) as f64,
            read_f32(R2_63F4_24) as f64,
            platform::read_u32(SDA_5630_SOUND_BANK),
            owner,
            channel,
            name as i32 as u32,
        );
    }
    platform::call3(0x8011_EB00, owner, low, u32::MAX);
    crate::game::layouts::RecDaIcePlcombobreakReqPlayer::at(player as usize)
        .set_owner_player(name as u8);
}

/// Posts the `0x8009F5F0` tile sound slot.
///
/// Resolves the slot through `0x8009F5F0`, maps it with `0x8009F710`, clamps the
/// channel and posts `0x800E20A0`, then stores the name byte.
///
/// # Original
/// - Ghidra: `FUN_8011D2B0` at `0x8011D2B0` (204 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011d2b0_FUN_8011d2b0.c`
/// - Removed: the `0x802DCD70`/`0x802DCDBC` prologue and epilogue pair
///   (`_savegpr_26`/`_restgpr_26`); the incoming `r3`/`r4` are the owner and
///   flag the export printed as that helper's "return".
///
/// # Arguments
/// * `owner` - background object (incoming `r3`).
/// * `low` - flag passed to [`da_ice_break_req`] (incoming `r4`).
/// * `event` - tile/event object (incoming `r5`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8009F5F0`, `0x8009F710`, `0x800E20A0` and [`da_ice_break_req`].
///
/// # Safety
/// `owner` and the `+0x60` vtable must be live.
///
/// # Confidence
/// medium - the sequence is literal; the slot id comes from a callee whose
/// prototype is inferred from its single argument.
pub unsafe fn da_ice_treadcombobreak_req(owner: u32, low: u32, event: usize) {
    let player = platform::call1(FUN_80162590, owner) as usize;
    let slot = platform::call1(W94_FUN_8009F5F0, event as u32);
    let channel = platform::call2(FUN_8009F710, (player + 0x510) as u32, slot);
    if (channel as i32) >= 8 {
        platform::call1(W94_FUN_800CE8C0, platform::read_u32(W94_SDA_56D0));
    }
    let bank = platform::read_u32(SDA_5630_SOUND_BANK);
    let vtable = platform::read_u32(event + DActor::OFFSET_VPTR) as usize;
    let get_name = crate::platform::guest_fn!(
        platform::read_u32(vtable + 0x6C) as usize,
        fn(usize) -> usize
    );
    let name = platform::read_u8(get_name(event)) as i8;
    call_f64_f64_u32_u32_u32_u32(
        FUN_800E20A0,
        read_f32(R2_63F8_ZERO) as f64,
        read_f32(R2_63F4_24) as f64,
        bank,
        owner,
        channel,
        name as i32 as u32,
    );
    platform::call3(0x8011_EB00, owner, low, u32::MAX);
    let vtable = platform::read_u32(event + DActor::OFFSET_VPTR) as usize;
    let get_name = crate::platform::guest_fn!(
        platform::read_u32(vtable + 0x6C) as usize,
        fn(usize) -> usize
    );
    crate::game::layouts::RecDaIceTreadcombobreakReqPlayer::at(player as usize)
        .set_owner_player(platform::read_u8(get_name(event)));
}

/// Posts the `0x8009F630` tile sound slot.
///
/// The variant of [`da_ice_treadcombobreak_req`] that resolves the slot through `0x8009F630`.
///
/// # Original
/// - Ghidra: `FUN_8011D380` at `0x8011D380` (204 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011d380_FUN_8011d380.c`
/// - Removed: the `0x802DCD70`/`0x802DCDBC` prologue and epilogue pair
///   (`_savegpr_26`/`_restgpr_26`); the incoming `r3`/`r4` are the owner and
///   flag the export printed as that helper's "return".
///
/// # Arguments
/// * `owner` - background object (incoming `r3`).
/// * `low` - flag passed to [`da_ice_break_req`] (incoming `r4`).
/// * `event` - tile/event object (incoming `r5`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8009F630`, `0x8009F710`, `0x800E20A0` and [`da_ice_break_req`].
///
/// # Safety
/// `owner` and the `+0x60` vtable must be live.
///
/// # Confidence
/// medium - the body is byte-for-byte the same ladder as [`da_ice_treadcombobreak_req`] with a
/// different slot getter.
pub unsafe fn da_ice_starbreak_req(owner: u32, low: u32, event: usize) {
    let player = platform::call1(FUN_80162590, owner) as usize;
    let slot = platform::call1(W94_FUN_8009F630, event as u32);
    let channel = platform::call2(FUN_8009F710, (player + 0x510) as u32, slot);
    // observed 0x8011D3BC: `cmpi cr0,3,r3,8` is a signed compare.
    if (channel as i32) > 7 {
        platform::call1(W94_FUN_800CE8C0, platform::read_u32(W94_SDA_56D0));
    }
    let bank = platform::read_u32(SDA_5630_SOUND_BANK);
    let vtable = platform::read_u32(event + DActor::OFFSET_VPTR) as usize;
    let get_name = crate::platform::guest_fn!(platform::read_u32(vtable + 0x6C) as usize, fn(usize) -> usize);
    let name = platform::read_u8(get_name(event)) as i8;
    call_f64_f64_u32_u32_u32_u32(
        FUN_800E20A0,
        read_f32(R2_63F8_ZERO) as f64,
        read_f32(R2_63F4_24) as f64,
        bank,
        owner,
        channel,
        name as i32 as u32,
    );
    crate::platform::in_frame(0x8011_EB00, || da_ice_break_req(owner as usize, low as u8, 0xFFFF_FFFF));
    let vtable = platform::read_u32(event + DActor::OFFSET_VPTR) as usize;
    let get_name = crate::platform::guest_fn!(platform::read_u32(vtable + 0x6C) as usize, fn(usize) -> usize);
    crate::game::layouts::RecDaIceStarbreakReqPlayer::at(player as usize).set_owner_player( platform::read_u8(get_name(event)));
}

/// Reacts to a `+0x2D == 4` event when the two child records differ.
///
/// Orders the two incoming records by their `0xAC` coordinate, and when the
/// partner's `+0x08` id is `0x19B` compares the two `+0x61C` child pointers; if
/// they already match the handler exits. Otherwise it posts [`da_ice_break_req`] with
/// the ordering flag and mirrors status bit `2`.
///
/// # Original
/// - Ghidra: `FUN_8011EA00` at `0x8011EA00` (168 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011ea00_FUN_8011ea00.c`
/// - Removed: the `0x802DCD74`/`0x802DCDC0` prologue and epilogue pair
///   (`_savegpr_27`/`_restgpr_27`); the incoming `r3`/`r4` are the two records
///   the export printed as that helper's "return". The duplicated early-return
///   epilogue was the same single `bl` at `+0x94`.
///
/// # Arguments
/// * `second` - first incoming record (`r3`), whose `+0xA1` bit is mirrored.
/// * `first` - second incoming record (`r4`), carrying `+0x2C`/`+0x2D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8011DCE0` twice and [`da_ice_break_req`]; writes the `r3` record's
/// `+0xA1`.
///
/// # Safety
/// Both records and their `+0x61C` children must be live.
///
/// # Confidence
/// medium - the ordering and child comparison are literal; the count-leading-zero
/// result is reduced to the boolean `0xAC` order.
pub unsafe fn da_ice_cc_call_back_water(second: usize, first: usize) {
    let cc = DCc::at(second);
    let object = DCcStageFieldsS::at(second).unk_4() as usize;
    let partner = DCcStageFieldsS::at(first).unk_4() as usize;
    let ordered = DBaseActor::at(object as usize).pos().x() <= DBaseActor::at(partner as usize).pos().x();
    if FBase::at(partner as usize).profile_name() == 0x19B {
        // observed 0x8011EA38/0x8011EA50: the argument is `partner` ([arg2+4]).
        let a = da_ice_get_manager(partner);
        let b = da_ice_get_manager(object);
        if b == a {
            return;
        }
    }
    if DCc::at(first).unk_2d() == 4 {
        crate::platform::in_frame(0x8011_EB00, || da_ice_break_req(object, ordered as u8, 0xFFFF_FFFF));
        cc.set_unk_a1(cc.unk_a1() | 2);
    }
}

/// Initialises the background actor's collision shape and grid variant.
///
/// Copies the player's `+0x38F` kind, runs `0x8011D450`, marks `+0x574` with
/// `0x40000000` when the shape test matches, installs the `0x802F4CB0` collision
/// record, fills `+0x164..+0x170` from the `+0x5B4`/`+0x5B8` extents, builds the
/// `0x8007FA40` shape with its three callbacks, seeds the `+0x544..+0x550`
/// frame times, sets the `+0x530` flags from `+0x608`, and finally stores the
/// name-kind byte in `+0x1E7`, `+0x2D1` and `+0x53D`.
///
/// # Original
/// - Ghidra: `FUN_8011C310` at `0x8011C310` (788 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011c310_FUN_8011c310.c`
///
/// # Arguments
/// * `this` - ice/grid map object being initialised.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Around twenty field writes plus three constructor/attribute calls.
///
/// # Safety
/// `this` must be live and `+0x394` must hold the name component.
///
/// # Confidence
/// medium - the field map and the constructor arguments are literal; the two
/// `0x80162590` call sites drop their argument in the export and are restored
/// to `this`, and the `LAB_` callbacks are stored by address.
pub unsafe fn da_ice_init_collision(this: usize) {
    let player = platform::call1(FUN_80162590, this as u32) as usize;
    crate::game::layouts::DActor::at(this as usize).set_layer(DActor::at(player as usize).layer());
    crate::platform::in_frame(0x8011_D450, || da_ice_set_bc(this));
    let component = this + DActorState::OFFSET_STATE_MGR;
    let name = vcall0(component, 0x28) as usize;
    if vcall1(name, 0x14, DATA_803758F8 as u32) != 0 {
        crate::game::layouts::DaIce::at(this as usize).set_unk_574(crate::game::layouts::DaIce::at(this as usize).unk_574() | 0x4000_0000);
    }
    let mut upper = crate::platform::GuestLocal::new( read_f32(W100_R2_5B38_ONE));
    let mut lower = crate::platform::GuestLocal::new( read_f32(W100_R2_5B34_NEG1));
    let named = {
        let mut found = false;
        for entry in [DATA_803758F8, DATA_80375878, DATA_803758B8] {
            let name = vcall0(component, 0x28) as usize;
            if vcall1(name, 0x14, entry as u32) != 0 {
                found = true;
                break;
            }
        }
        found
    };
    // observed 0x8011C3E4/0x8011C41C: `bc 4,2` takes the 0x8006FA40 pair when
    // the name test is non-zero, i.e. when the entry matched.
    if named {
        platform::call2(
            FUN_8006FA40,
            (this + DActor::OFFSET_BC) as u32,
            (upper.as_mut_ptr() as *mut f32) as u32,
        );
        platform::call2(
            FUN_8006FA40,
            (this + DActor::OFFSET_BC) as u32,
            (lower.as_mut_ptr() as *mut f32) as u32,
        );
    }
    platform::call3(
        FUN_8008C3E0,
        (this + DActor::OFFSET_CC) as u32,
        this as u32,
        W100_DATA_802F4CB0 as u32,
    );
    let half = read_f32(W100_R2_5B5C_HALF);
    let span = half * crate::game::layouts::DaIce::at(this as usize).unk_5b8();
    let zero = read_f32(W100_R2_5B54_ZERO);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_1c(zero);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_20(span);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_24(half * crate::game::layouts::DaIce::at(this as usize).unk_5b4());
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_28(span - read_f32(W100_R2_5B68_ONE));
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_8(player as u32);
    if crate::game::layouts::DaIce::at(this as usize).unk_600() > 0 {
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_2d(9);
    }
    let guard = read_f32(W100_R2_5B54_ZERO) as f64;
    let depth = (half * crate::game::layouts::DaIce::at(this as usize).unk_5b4()) as f64;
    let width = (half * crate::game::layouts::DaIce::at(this as usize).unk_5b8()) as f64;
    {
        let f = crate::platform::guest_fn!(W100_FUN_8007FA40, fn(f64, f64, f64, f64, u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
        f(
            guard,
            guard,
            guard,
            guard,
            (this + DaIce::OFFSET_UNK_460) as u32,
            this as u32,
            W100_FUN_8011E1A0 as u32,
            W100_FUN_8011E020 as u32,
            W100_FUN_8011E420 as u32,
            1,
            0,
            0,
        );
    }
    let scale = read_f32(W100_R2_5B2C_0_125) as f64;
    crate::game::layouts::DaIce::at(this as usize).set_unk_4ac(0x8011_E6A0);
    crate::game::layouts::DaIce::at(this as usize).set_unk_4b0(0x8011_E680);
    crate::game::layouts::DaIce::at(this as usize).set_unk_4b4(0x8011_E6C0);
    crate::game::layouts::DaIce::at(this as usize).set_unk_544(zero.to_bits());
    crate::game::layouts::DaIce::at(this as usize).set_unk_548(zero.to_bits());
    crate::game::layouts::DaIce::at(this as usize).set_unk_54c((depth * scale) as f32);
    if crate::game::layouts::DaIce::at(this as usize).unk_5ec() == 0 {
        crate::game::layouts::DaIce::at(this as usize).set_unk_550(((crate::game::layouts::DaIce::at(this as usize).unk_5b8() as f64) * scale) as f32);
    } else {
        crate::game::layouts::DaIce::at(this as usize).set_unk_550((width * scale) as f32);
    }
    crate::game::layouts::DaIce::at(this as usize).set_unk_53e(crate::game::layouts::DActor::at(this as usize).layer());
    crate::game::layouts::DaIce::at(this as usize).set_unk_530(0);
    crate::game::layouts::DaIce::at(this as usize).set_unk_52c(1);
    platform::call2(
        W100_FUN_8007FD80,
        (this + DaIce::OFFSET_UNK_460) as u32,
        W100_R2_5B30_ZERO as u32,
    );
    let flags = if crate::game::layouts::DaIce::at(this as usize).unk_608() & 1 == 0 {
        0xC08
    } else {
        0xD68
    };
    crate::game::layouts::DaIce::at(this as usize).set_unk_530(crate::game::layouts::DaIce::at(this as usize).unk_530() | flags);
    let mut kind = 3u8;
    if DAcPyStageFieldsS::at(player).unk_4fc() & 4 != 0 {
        kind = crate::game::layouts::GlbW100DataAt8042bb18::at(W100_DATA_8042BB18 as usize).unk_0(crate::game::layouts::RecDaIceInitCollisionPlayer::at(player as usize).unk_391() as usize);
    }
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_9f(kind);
    crate::game::layouts::DActor::at(this as usize).bc().set_unk_e5(kind);
    crate::game::layouts::DaIce::at(this as usize).set_unk_53d(kind);
}

/// Per-frame ground contact of the ice/grid map object.
///
/// Probes the underside, advances the object's own `+0x5F4` height, and either
/// keeps it on the ground (`+0x5CC` speed test, `+0x274` bit `0x200000`), arms
/// the detach path, or posts the `0x803757B8` contact record. State `+0x614 == 5`
/// selects the `0x803757F8` record instead.
///
/// # Original
/// - Ghidra: `FUN_8011FCF0` at `0x8011FCF0` (408 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011fcf0_FUN_8011fcf0.c`
///
/// # Arguments
/// * `this` - ice/grid map object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May write `+0xB0`; up to four sub-object calls and one `+0x18` post.
///
/// # Safety
/// `+0x394` must hold the name component and `+0x1EC` a live collider.
///
/// # Confidence
/// medium - the guards, the speed test and the posted records are literal; the
/// two argument-less `0x80075270`/`0x80162590` calls take `this` and the object
/// respectively, inferred from the surrounding bodies.
pub unsafe fn da_ice_execute_state_sink(this: usize) {
    let previous = crate::game::layouts::DaIce::at(this as usize).unk_5f4();
    w98_call_f64_f64_u32_u32(
        FUN_80075270,
        crate::game::layouts::DBaseActor::at(this as usize)
            .pos()
            .x() as f64,
        crate::game::layouts::DBaseActor::at(this as usize)
            .pos()
            .y() as f64,
        crate::game::layouts::DActor::at(this as usize).layer() as u32,
        (this + DaIce::OFFSET_UNK_5F4) as u32,
    );
    let delta = crate::game::layouts::DaIce::at(this as usize).unk_5f4() - previous;
    let floor = crate::game::layouts::DaIce::at(this as usize).unk_5f4()
        - read_f32(W100_R2_5B5C_HALF) * crate::game::layouts::DaIce::at(this as usize).unk_5b8();
    if !(delta < read_f32(W100_R2_5B54_ZERO)
        && crate::game::layouts::DBaseActor::at(this as usize)
            .pos()
            .y()
            >= floor)
    {
        platform::call1(FUN_8011DAB0, this as u32);
        platform::call1(FUN_8006CD40, this as u32);
        platform::call1(FUN_80162590, this as u32);
        platform::call1(FUN_8011DCE0, this as u32);
        // bge branches when LT is clear, including unordered comparisons.
        if !(crate::game::layouts::DBaseActor::at(this as usize)
            .speed()
            .y()
            .abs()
            < crate::game::layouts::DaIce::at(this).unk_5cc())
        {
            if (FBase::at(this).params() >> 16) & 3 != 2 {
                let saved = crate::game::layouts::DBaseActor::at(this as usize)
                    .pos()
                    .y();
                if platform::call1(FUN_8006DB30, (this + DActor::OFFSET_BC) as u32) != 0 {
                    if crate::game::layouts::DActor::at(this as usize)
                        .bc()
                        .unk_88()
                        & 0x20_0000
                        == 0
                    {
                        let mut result = crate::platform::GuestLocal::at_frame(0x8, [0u32; 1]);
                        if platform::call2(FUN_8011EE80, this as u32, result.as_mut_ptr() as u32)
                            != 0
                            && result[0] != 0
                        {
                            platform::call1(W100_FUN_8011EBB0, this as u32);
                        }
                    } else {
                        crate::game::layouts::DBaseActor::at(this as usize)
                            .pos()
                            .set_y(saved);
                    }
                }
            }
        } else if crate::game::layouts::DaIce::at(this as usize).unk_614() == 5 {
            vcall1(
                this + DActorState::OFFSET_STATE_MGR,
                0x18,
                W100_DATA_803757F8 as u32,
            );
        } else {
            vcall1(
                this + DActorState::OFFSET_STATE_MGR,
                0x18,
                DATA_80375738 as u32,
            );
        }
    } else {
        crate::game::layouts::DBaseActor::at(this as usize)
            .pos()
            .set_y(floor);
        vcall1(
            this + DActorState::OFFSET_STATE_MGR,
            0x18,
            DATA_803757B8 as u32,
        );
    }
}

/// Runs the four-branch ground/contact step of the fall actor.
///
/// The `+0x360` state word selects between the descending timer (`+0x5CC`
/// climbs to `0x802F5A9C`, then the drop scale is seeded from
/// `0x802F4CA0[+0x618]`) and the landed state (which restores `+0x5CC` and
/// `+0x5C8` and returns to state `1`). The ground probe through `0x80075270`
/// then compares `+0xB0` with `+0x5F4` minus half of the `+0x5B8` extent and
/// posts `0x803756F8`, `0x80375738` or `0x803757B8` on the `+0x394` component.
///
/// # Original
/// - Ghidra: `FUN_801200C0` at `0x801200C0` (472 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801200c0_FUN_801200c0.c`
///
/// # Arguments
/// * `object` - WorldMap fall/splash actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to six field writes, one ground probe and one `+0x394` event.
///
/// # Safety
/// `object` must be live; `+0x394` must hold a readable event component.
///
/// # Confidence
/// medium - every guard, store and call is literal; the `unaff_GQR0` block's
/// `ldexpf` result is discarded, so the float operands are the plain `r2`
/// loads shown in the body.
pub unsafe fn da_ice_execute_state_small_float(object: usize) {
    platform::call1(W102_FUN_8011DAB0, object as u32);
    platform::call1(W102_FUN_8006CD40, object as u32);
    let state = crate::game::layouts::DActor::at(object as usize).action_state() as i32;
    if state == 1 {
        let limit = read_f32(W102_R2_5A9C);
        let mut timer =
            crate::game::layouts::DaIce::at(object as usize).unk_5cc() + read_f32(W102_R2_5AA0);
        if limit <= timer {
            timer = limit;
        }
        crate::game::layouts::DaIce::at(object as usize).set_unk_5cc(timer);
        if platform::call2(W102_FUN_8011EE80, object as u32, 0) != 0 {
            let scale = read_f32(W102_R2_5A94);
            let per_kind = read_f32(
                (W102_DAT_802F4CA0 as u32).wrapping_add(
                    ((crate::game::layouts::DaIce::at(object as usize).unk_618() as i32) as u32)
                        .wrapping_mul(4),
                ) as usize,
            );
            crate::game::layouts::DaIce::at(object as usize).set_unk_5cc(read_f32(W102_R2_5A98));
            crate::game::layouts::DActor::at(object as usize).set_action_state(2);
            crate::game::layouts::DaIce::at(object as usize).set_unk_5c8(scale * per_kind);
        }
    } else if state == 2 {
        let mut contact = crate::platform::GuestLocal::<u32>::at_frame(0x8, 0u32);
        if platform::call2(
            W102_FUN_8011EE80,
            object as u32,
            (contact.as_mut_ptr() as *mut u32) as u32,
        ) == 0
        {
            crate::game::layouts::DaIce::at(object as usize).set_unk_5cc(read_f32(R2_5B54_ZERO));
            crate::game::layouts::DaIce::at(object as usize).set_unk_5c8(read_f32(R2_5B5C_HALF));
            crate::game::layouts::DActor::at(object as usize).set_action_state(1);
        } else if *contact != 0 {
            crate::game::layouts::DaIce::at(object as usize).set_unk_5c0(2);
            vcall1(
                object + DActorState::OFFSET_STATE_MGR,
                0x18,
                W102_DAT_803756F8 as u32,
            );
            // observed: the export jumps past the rest of the body here.
            return;
        }
    }
    let previous = crate::game::layouts::DaIce::at(object as usize).unk_5f4();
    w102_call_f64_f64_u32_u32(
        W102_FUN_80075270,
        crate::game::layouts::DBaseActor::at(object as usize)
            .pos()
            .x() as f64,
        crate::game::layouts::DBaseActor::at(object as usize)
            .pos()
            .y() as f64,
        crate::game::layouts::DActor::at(object as usize).layer() as u32,
        (object + DaIce::OFFSET_UNK_5F4) as u32,
    );
    let ground = crate::game::layouts::DaIce::at(object as usize).unk_5f4();
    let threshold = ground
        - read_f32(R2_5B5C_HALF) * crate::game::layouts::DaIce::at(object as usize).unk_5b8();
    if !(crate::game::layouts::DBaseActor::at(object as usize)
        .pos()
        .y()
        >= threshold)
    {
        if !(ground > previous) {
            if platform::call2(W102_FUN_8006EF40, (object + DActor::OFFSET_BC) as u32, 0) != 0 {
                platform::call1(W102_FUN_8011EBB0, object as u32);
            }
        } else {
            vcall1(
                object + DActorState::OFFSET_STATE_MGR,
                0x18,
                W102_DAT_80375738 as u32,
            );
        }
    } else {
        vcall1(
            object + DActorState::OFFSET_STATE_MGR,
            0x18,
            W102_DAT_803757B8 as u32,
        );
    }
}

/// Grounds the fall actor and posts the matching layout event.
///
/// Probes the ground at `+0xB0`, then either (a) lets the actor drop with the
/// `0x8015F140` easing into `+0xEC` (rate `0x802F5A84` in contact state `2`,
/// otherwise `0x802F5A80`), snapping it to zero once the remaining distance is
/// below `0x802F5B2C`, or (b) clamps `+0xB0` to the probed height and runs the
/// `+0x394` event pair.
///
/// # Original
/// - Ghidra: `FUN_80120520` at `0x80120520` (500 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80120520_FUN_80120520.c`
///
/// # Arguments
/// * `object` - WorldMap fall/splash actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xB0`, `+0xEC` and `+0x274`, probes the ground, runs the collider
/// query and posts one `+0x394` event (two on the clamped path).
///
/// # Safety
/// `object` must be live with a readable `+0x394` component and `+0x1EC`
/// collider.
///
/// # Confidence
/// medium - the branch ladder, the two easing calls and every store are
/// literal; the `unaff_GQR0` scaffolding's `ldexpf` result is discarded.
pub unsafe fn da_ice_execute_state_push_sink(object: usize) {
    let previous = crate::game::layouts::DaIce::at(object as usize).unk_5f4();
    w102_call_f64_f64_u32_u32(
        W102_FUN_80075270,
        crate::game::layouts::DBaseActor::at(object as usize)
            .pos()
            .x() as f64,
        crate::game::layouts::DBaseActor::at(object as usize)
            .pos()
            .y() as f64,
        crate::game::layouts::DActor::at(object as usize).layer() as u32,
        (object + DaIce::OFFSET_UNK_5F4) as u32,
    );
    let ground = crate::game::layouts::DaIce::at(object as usize).unk_5f4();
    let zero = read_f32(R2_5B54_ZERO);
    let clamp = ground
        - read_f32(R2_5B5C_HALF) * crate::game::layouts::DaIce::at(object as usize).unk_5b8();
    if !(ground - previous < zero
        && crate::game::layouts::DBaseActor::at(object as usize)
            .pos()
            .y()
            >= clamp)
    {
        if crate::game::layouts::DBaseActor::at(object as usize)
            .speed()
            .y()
            < zero
        {
            let contact = (crate::game::layouts::DaIce::at(object as usize).unk_5c0() as i32) == 2;
            let rate = if contact {
                read_f32(W102_R2_5A84)
            } else {
                read_f32(W102_R2_5A80)
            };
            let limit = if contact {
                read_f32(W102_R2_5A8C)
            } else {
                read_f32(R2_5B5C_HALF)
            };
            let remaining = w102_ease(
                zero as f64,
                rate as f64,
                limit as f64,
                zero as f64,
                object + DBaseActor::OFFSET_SPEED + 4,
            );
            if remaining < read_f32(W102_R2_5B2C) as f64 {
                crate::game::layouts::DBaseActor::at(object as usize)
                    .speed()
                    .set_y(zero);
            }
        }
        platform::call1(W102_FUN_8006CD40, object as u32);
        if !(crate::game::layouts::DBaseActor::at(object as usize)
            .speed()
            .y()
            >= zero)
        {
            if ((FBase::at(object).params() >> 16) & 3) != 2 {
                let height = crate::game::layouts::DBaseActor::at(object as usize)
                    .pos()
                    .y();
                if platform::call1(W102_FUN_8006DB30, (object + DActor::OFFSET_BC) as u32) != 0 {
                    if (crate::game::layouts::DActor::at(object as usize)
                        .bc()
                        .unk_88()
                        & 0x20_0000)
                        == 0
                    {
                        let mut contact = crate::platform::GuestLocal::<u32>::at_frame(0x8, 0u32);
                        if platform::call2(
                            W102_FUN_8011EE80,
                            object as u32,
                            (contact.as_mut_ptr() as *mut u32) as u32,
                        ) != 0
                            && *contact != 0
                        {
                            platform::call1(W102_FUN_8011EBB0, object as u32);
                        }
                    } else {
                        crate::game::layouts::DBaseActor::at(object as usize)
                            .pos()
                            .set_y(height);
                    }
                }
            }
        } else {
            let state = crate::game::layouts::DaIce::at(object as usize).unk_5c0() as i32;
            if state == 0 || state == 2 {
                vcall1(
                    object + DActorState::OFFSET_STATE_MGR,
                    0x18,
                    W102_DAT_80375778 as u32,
                );
            } else {
                vcall1(
                    object + DActorState::OFFSET_STATE_MGR,
                    0x18,
                    W102_DAT_80375738 as u32,
                );
            }
        }
    } else {
        crate::game::layouts::DBaseActor::at(object as usize)
            .pos()
            .set_y(clamp);
        vcall1(
            object + DActorState::OFFSET_STATE_MGR,
            0x18,
            W102_DAT_803757B8 as u32,
        );
        vcall0(object + DActorState::OFFSET_STATE_MGR, 0x1C);
    }
}

/// Advances the fall actor's `+0x604` countdown and posts the landing events.
///
/// At zero the three-axis speed `+0xE8..+0xF0` is zeroed and `0x803758B8` is
/// posted; at `0x28` the contact word `+0x5DC` is set to `1`. The actor then
/// queries `0x8011EDA0`; without a contact record it places the two collider
/// layers from the `r2 - 0x5A68` word pair and restores `+0xB0` around
/// `0x8006DB30`, otherwise it reports the impact through `0x8011EB00`.
///
/// # Original
/// - Ghidra: `FUN_80120B40` at `0x80120B40` (304 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80120b40_FUN_80120b40.c`
///
/// # Arguments
/// * `object` - WorldMap fall/splash actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two collider writes, one layout event, one impact report and a `+0xB0`
/// restore.
///
/// # Safety
/// `object` must be live; `+0x1EC` must be a live collider.
///
/// # Confidence
/// medium - every branch and call is literal; the `unaff_GQR0` block's
/// `ldexpf` result is discarded.
pub unsafe fn da_ice_execute_state_air(object: usize) {
    let timer = (crate::game::layouts::DaIce::at(object as usize).unk_604() as i32) - 1;
    crate::game::layouts::DaIce::at(object as usize).set_unk_604(timer as u32);
    if timer == 0 {
        let zero = platform::read_u32(R2_5B54_ZERO);
        crate::game::layouts::DBaseActor::at(object as usize).speed().set_x(f32::from_bits(zero));
        crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(f32::from_bits(zero));
        crate::game::layouts::DBaseActor::at(object as usize).speed().set_z(f32::from_bits(zero));
        vcall1(object + DActorState::OFFSET_STATE_MGR, 0x18, W102_DAT_803758B8 as u32);
    } else if timer == 0x28 {
        crate::game::layouts::DaIce::at(object as usize).set_unk_5dc(1);
    }
    let mut record = crate::platform::GuestLocal::<u32>::new( 0xFFFF_FFFFu32);
    if platform::call2(
        W102_FUN_8011EDA0,
        object as u32,
        ((record.as_mut_ptr() as *mut u32)) as u32,
    ) == 0
    {
        // observed 0x80120BFC/0x80120C04: the pair is loaded from `r2 - 0x5A68`
        // (0x8042D618: 1.0f, -1.0f); the `SDA_BASE` constant pointed elsewhere.
        let leading = (crate::game::layouts::DBaseActor::at(object as usize).pos().x() - crate::game::layouts::DActor::at(object as usize).bc().unk_4c()
            < read_f32(R2_5B54_ZERO)) as u32;
        platform::call2(
            W102_FUN_80072CB0,
            (object + DActor::OFFSET_BC) as u32,
            W102_R2_5A68 as u32 + leading * 4,
        );
        platform::call2(
            W102_FUN_80072CB0,
            (object + DActor::OFFSET_BC) as u32,
            W102_R2_5A68 as u32 + (leading ^ 1) * 4,
        );
        let height = crate::game::layouts::DBaseActor::at(object as usize).pos().y();
        platform::call1(W102_FUN_8006DB30, (object + DActor::OFFSET_BC) as u32);
        crate::game::layouts::DBaseActor::at(object as usize).pos().set_y(height);
    } else {
        let kind = platform::call1(W102_FUN_800B2EE0, 2);
        platform::call3(W102_FUN_8011EB00, object as u32, kind, *record);
    }
}

/// Per-frame ground/layer step of the fall actor.
///
/// Refreshes the `+0x148` layout component and the collider, selects the
/// leading contact layer from the `r2 - 0x5A60` pair, probes the ground once
/// (`+0xB0 + 0x802F5A54 * +0x5B8`) and dispatches the contact kind: `1` runs
/// the `+0xC8` vtable slot with `0x802F5B68` and posts `0x80375938`, `3`/`4`
/// run `0x8011F430`/`0x8011F520` and post `0x80375978`. Without a contact it
/// compares `+0xB0` with `+0x5FC` and posts `0x803758F8`, or reports the
/// distance through `0x80066630`/`0x80198C30`.
///
/// # Original
/// - Ghidra: `FUN_80120D30` at `0x80120D30` (672 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80120d30_FUN_80120d30.c`
///
/// # Arguments
/// * `object` - WorldMap fall/splash actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two layer writes, one ground probe, up to three effect/impact calls and one
/// layout event.
///
/// # Safety
/// `object` must be live; `+0x1EC` must be a collider and `+0x394` an event
/// component.
///
/// # Confidence
/// medium - the ladder, the probe and the stores are literal; the vtable slot
/// `0xC8` takes the receiver as its first integer argument and one `f64`, which
/// the export prints as `(double, this, &record)`.
pub unsafe fn da_ice_execute_state_fall(object: usize) {
    platform::call1(W102_FUN_8008C330, (object + DActor::OFFSET_CC) as u32);
    platform::call1(W102_FUN_8006CDE0, object as u32);
    platform::call1(W102_FUN_8006CD40, object as u32);
    platform::call1(W102_FUN_8011DCE0, object as u32);
    let leading = (crate::game::layouts::DBaseActor::at(object as usize).pos().x() - crate::game::layouts::DActor::at(object as usize).bc().unk_4c() < read_f32(R2_5B54_ZERO))
        as u32;
    // observed 0x80120D94/0x80120D9C: the pair is loaded from `r2 - 0x5A60`
    // (0x8042D620: 1.0f, -1.0f); the `SDA_BASE` constant pointed elsewhere.
    platform::call2(
        W102_FUN_80072CB0,
        (object + DActor::OFFSET_BC) as u32,
        W102_R2_5A60 as u32 + leading * 4,
    );
    platform::call2(
        W102_FUN_80072CB0,
        (object + DActor::OFFSET_BC) as u32,
        W102_R2_5A60 as u32 + (leading ^ 1) * 4,
    );
    if platform::call1(W102_FUN_80072BC0, (object + DActor::OFFSET_BC) as u32) == 0 {
        let mut ground = crate::platform::GuestLocal::new( read_f32(R2_5B54_ZERO));
        let kind = w102_call_f64_f64_u32_u32(
            W102_FUN_80075270,
            crate::game::layouts::DBaseActor::at(object as usize).pos().x() as f64,
            (crate::game::layouts::DBaseActor::at(object as usize).pos().y() + read_f32(W102_R2_5A54) * crate::game::layouts::DaIce::at(object as usize).unk_5b8()) as f64,
            crate::game::layouts::DActor::at(object as usize).layer() as u32,
            ((ground.as_mut_ptr() as *mut f32)) as u32,
        );
        if kind == 1 {
            crate::game::layouts::DBaseActor::at(object as usize).speed().set_x(read_f32(R2_5B54_ZERO));
            let mut record = crate::platform::GuestLocal::new( [
                crate::game::layouts::DBaseActor::at(object as usize).pos().x(),
                *ground,
                read_f32(W102_R2_5AC4),
            ]);
            vcall60_f64_u32(
                object,
                0xC8,
                read_f32(W102_R2_5B68) as f64,
                record.as_mut_ptr() as u32,
            );
            vcall1(object + DActorState::OFFSET_STATE_MGR, 0x18, W102_DAT_80375938 as u32);
        } else if kind == 3 {
            crate::game::layouts::DBaseActor::at(object as usize).speed().set_x(read_f32(R2_5B54_ZERO));
            platform::call1(W102_FUN_8011F430, object as u32);
            vcall1(object + DActorState::OFFSET_STATE_MGR, 0x18, W102_DAT_80375978 as u32);
        } else if kind == 4 {
            crate::game::layouts::DBaseActor::at(object as usize).speed().set_x(read_f32(R2_5B54_ZERO));
            platform::call1(W102_FUN_8011F520, object as u32);
            vcall1(object + DActorState::OFFSET_STATE_MGR, 0x18, W102_DAT_80375978 as u32);
        }
    } else {
        let drop = (crate::game::layouts::DBaseActor::at(object as usize).pos().y() - crate::game::layouts::DaIce::at(object as usize).unk_5fc()).abs() as f64;
        let target = platform::call1(W102_FUN_80162590, object as u32) as usize;
        if (DAcPyStageFieldsS::at(target).unk_4fc() & 0x2_0000) != 0
            || read_f32(W102_R2_5B10) as f64 <= drop
        {
            let kind = platform::call1(W102_FUN_800B2EE0, 2);
            let mut matrix = crate::platform::GuestLocal::new( [0u32; 3]);
            platform::call2(
                W102_FUN_8006CED0,
                matrix.as_mut_ptr() as u32,
                object as u32,
            );
            platform::call5(
                W102_FUN_80066630,
                platform::read_u32(W102_SDA_5940),
                matrix.as_mut_ptr() as u32,
                kind & 0xFF,
                1,
                0,
            );
            platform::call3(W102_FUN_8011EB00, object as u32, kind ^ 1, 0xFFFF_FFFF);
        } else {
            if read_f32(W102_R2_5A58) as f64 <= drop {
                let group = platform::read_u32(W102_SDA_5920);
                let mut vector = crate::platform::GuestLocal::new( [0u32; 2]);
                platform::call2(
                    W102_FUN_8006A4B0,
                    vector.as_mut_ptr() as u32,
                    (object + DBaseActor::OFFSET_POS) as u32,
                );
                platform::call4(
                    W102_FUN_80198C30,
                    group,
                    0x26F,
                    vector.as_mut_ptr() as u32,
                    0,
                );
            }
            crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(read_f32(R2_5B54_ZERO));
            vcall1(object + DActorState::OFFSET_STATE_MGR, 0x18, W102_DAT_803758F8 as u32);
        }
    }
}

/// Grounds the fall actor with a single `0x80075CA0` probe.
///
/// Eases `+0xEC` toward zero with the `0x8015F140` pair `0x802F5A4C`
/// (rate) / `0x802F5B5C` (limit) when the speed is negative, then either flips
/// `+0x175`/`+0x184`/`+0xE8` and runs the `+0x394` slot pair, or reports the
/// impact when `|+0xE8|` exceeds `0x802F5A48`.
///
/// # Original
/// - Ghidra: `FUN_80121090` at `0x80121090` (328 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80121090_FUN_80121090.c`
///
/// # Arguments
/// * `object` - WorldMap fall/splash actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xEC`, `+0x175`, `+0x184`, `+0xE8`, decrements `+0x604`, runs the
/// collider queries and posts one `+0x394` event.
///
/// # Safety
/// `object` must be live; `+0x394` must hold a readable event component.
///
/// # Confidence
/// medium - the guards, the easing call and the stores are literal; the
/// `unaff_GQR0` block's `ldexpf` result is discarded.
pub unsafe fn da_ice_execute_state_dive(object: usize) {
    let zero = read_f32(R2_5B54_ZERO) as f64;
    let height = crate::game::layouts::DBaseActor::at(object as usize)
        .pos()
        .y() as f64;
    if (crate::game::layouts::DBaseActor::at(object as usize)
        .speed()
        .y() as f64)
        < zero
    {
        let remaining = w102_ease(
            zero,
            read_f32(W102_R2_5A4C) as f64,
            read_f32(R2_5B5C_HALF) as f64,
            zero,
            object + DBaseActor::OFFSET_SPEED + 4,
        );
        if remaining < read_f32(W102_R2_5A48) as f64 {
            crate::game::layouts::DBaseActor::at(object as usize)
                .speed()
                .set_y(read_f32(R2_5B54_ZERO));
        }
    }
    platform::call1(W102_FUN_8006CD90, object as u32);
    platform::call1(W102_FUN_8006CD40, object as u32);
    let floor = read_f32(R2_5B54_ZERO);
    let timer = (crate::game::layouts::DaIce::at(object as usize).unk_604() as i32).wrapping_sub(1);
    crate::game::layouts::DaIce::at(object as usize).set_unk_604(timer as u32);
    if !(crate::game::layouts::DBaseActor::at(object as usize)
        .speed()
        .y()
        >= floor)
        || !(crate::game::layouts::DBaseActor::at(object as usize)
            .speed()
            .x()
            .abs()
            < crate::game::layouts::DBaseActor::at(object as usize).accel())
    {
        if platform::call1(W102_FUN_8006DB30, (object + DActor::OFFSET_BC) as u32) != 0 {
            crate::game::layouts::DBaseActor::at(object as usize)
                .pos()
                .set_y(height as f32);
        }
        if platform::call2(W102_FUN_8006FA40, (object + DActor::OFFSET_BC) as u32, 0) != 0 {
            platform::call3(
                W102_FUN_8011EB00,
                object as u32,
                (crate::game::layouts::DActor::at(object as usize).facing() ^ 1) as u32,
                (crate::game::layouts::DActor::at(object as usize).owner_player() as u8) as i8
                    as u32,
            );
        }
    } else {
        crate::game::layouts::DActor::at(object as usize)
            .cc()
            .set_unk_2d(0);
        crate::game::layouts::DActor::at(object as usize)
            .cc()
            .set_unk_3c(W102_FUN_8011EA00 as u32);
        crate::game::layouts::DBaseActor::at(object as usize)
            .speed()
            .set_x(floor);
        vcall1(
            object + DActorState::OFFSET_STATE_MGR,
            0x18,
            W102_DAT_80375738 as u32,
        );
        vcall0(object + DActorState::OFFSET_STATE_MGR, 0x1C);
    }
}

/// Sets the actor's `+0xE8..+0xF0` landing triple and its contact bits.
///
/// Reads the player record through `0x8005F900`, scales the third axis, then
/// sets the same six flag words wave 91's `0x80121760` uses (`+0x530` bit
/// `0x1000`, `+0x175 = 9`, `+0x178 |= 0xB0`, `+0x17C` mask `0xFFFBFFFF` plus
/// `0x200`, `+0x564 |= 0x9C0000`, `+0x554 |= 0xC0000`, `+0x574 |= 0x9C0000`)
/// and records the player byte at `+0x284`.
///
/// # Original
/// - Ghidra: `FUN_80121990` at `0x80121990` (292 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80121990_FUN_80121990.c`
///
/// # Arguments
/// * `object` - WorldMap player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Eight field writes, one player-record lookup and one model call.
///
/// # Safety
/// `object` must be live and `+0x38D` must index the player table.
///
/// # Confidence
/// medium - the flag words and stores are literal; the `fVar5 < fVar6 &&
/// fVar6 < fVar5` comparison is reproduced exactly as the export prints it.
pub unsafe fn da_ice_initialize_state_throw(object: usize) {
    let player = platform::call1(W102_FUN_8005F900, (crate::game::layouts::DActor::at(object as usize).owner_player() as u8) as i8 as u32) as usize;
    let quarter = read_f32(W102_R2_5A94);
    let side = crate::game::layouts::DActor::at(object as usize).facing() as usize * 4;
    let speed = DBaseActor::at(player as usize).speed().x();
    let left = read_f32(W102_R2_5A28 + side);
    let right = read_f32(W102_R2_5A20 + side);
    crate::game::layouts::DBaseActor::at(object as usize).set_accel(read_f32(W102_R2_5A18));
    let mut value = left + quarter * speed;
    crate::game::layouts::DBaseActor::at(object as usize).speed_target().set_x(right);
    // observed: the export prints `(fVar5 < fVar6) && (fVar6 < fVar5)`, which
    // can never hold; it is kept verbatim rather than "fixed".
    if value < right && right < value {
        value = right;
    }
    crate::game::layouts::DBaseActor::at(object as usize).speed().set_x(value);
    crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(read_f32(R2_5AFC_NEG1));
    crate::game::layouts::DBaseActor::at(object as usize).speed().set_z(read_f32(R2_5B54_ZERO));
    platform::call1(W102_FUN_80065CB0, object as u32);
    let floor = read_f32(W102_R2_5A30);
    crate::game::layouts::DaIce::at(object as usize).set_unk_530(crate::game::layouts::DaIce::at(object as usize).unk_530() | 0x1000);
    crate::game::layouts::DActor::at(object as usize).cc().set_unk_2d(9);
    crate::game::layouts::DActor::at(object as usize).cc().set_unk_30(crate::game::layouts::DActor::at(object as usize).cc().unk_30() | 0xB0);
    crate::game::layouts::DActor::at(object as usize).cc().set_unk_34((crate::game::layouts::DActor::at(object as usize).cc().unk_34() & 0xFFFB_FFFF) | 0x200);
    crate::game::layouts::DaIce::at(object as usize).set_unk_564(crate::game::layouts::DaIce::at(object as usize).unk_564() | 0x9C_0000);
    crate::game::layouts::DaIce::at(object as usize).set_unk_554(crate::game::layouts::DaIce::at(object as usize).unk_554() | 0xC_0000);
    crate::game::layouts::DaIce::at(object as usize).set_unk_574(crate::game::layouts::DaIce::at(object as usize).unk_574() | 0x9C_0000);
    if floor < crate::game::layouts::DBaseActor::at(object as usize).pos().z() {
        crate::game::layouts::DBaseActor::at(object as usize).pos().set_z(floor);
    }
    DaIce::at(object).set_unk_284(crate::game::layouts::DActor::at(object as usize).owner_player() as u8);
}

/// Probes four points around the actor for a ground contact.
///
/// The half-width is `r2-0x5B5C * +0x5B4 - r2-0x5B04`. The four probes test
/// `x - h`, `x + h` at the leading edge, then `x - h`, `x + h` at the trailing
/// edge. The first non-zero result wins; the fourth result is returned
/// unchanged when all four miss.
///
/// # Original
/// - Ghidra: `FUN_8011EC10` at `0x8011EC10` (248 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011ec10_FUN_8011ec10.c`
///
/// # Arguments
/// * `object` - actor with `+0xAC`/`+0xB0` position, `+0x5B4` half-width scale,
///   `+0x5B8` vertical offset and `+0x38F` collider layer.
///
/// # Returns
/// `1` for any hit, otherwise the fourth probe's raw result.
///
/// # Side effects
/// Four calls to `0x800767F0`; no stores.
///
/// # Safety
/// `object` must be live and `0x800767F0` must accept `(f64, f64, u32)`.
///
/// # Confidence
/// medium - the four probes, the short-circuit returns and the arithmetic are
/// literal; the probe's third argument role (layer) is inferred from `+0x38F`.
pub unsafe fn da_ice_check_net_in(object: usize) -> u32 {
    let ice = DaIce::at(object);
    let base_actor = DBaseActor::at(object);
    let half_width =
        read_f32(W103_R2_5B5C) * ice.unk_5b4() - read_f32(W103_R2_5B04);
    let x = base_actor.pos().x();
    let upper_y = base_actor.pos().y() + ice.unk_5b8() - read_f32(W103_R2_5B04);
    let lower_y = read_f32(W103_R2_5B04) + base_actor.pos().y();
    let layer = DActor::at(object).layer() as u32;
    if call_f64_f64_u32_ret(
        W103_FUN_800767F0,
        (x - half_width) as f64,
        upper_y as f64,
        layer,
    ) != 0
    {
        return 1;
    }
    if call_f64_f64_u32_ret(
        W103_FUN_800767F0,
        (x + half_width) as f64,
        upper_y as f64,
        layer,
    ) != 0
    {
        return 1;
    }
    if call_f64_f64_u32_ret(
        W103_FUN_800767F0,
        (x - half_width) as f64,
        lower_y as f64,
        layer,
    ) != 0
    {
        return 1;
    }
    call_f64_f64_u32_ret(
        W103_FUN_800767F0,
        (x + half_width) as f64,
        lower_y as f64,
        layer,
    )
}

/// Resolves a grabbed object's position for the effect record.
///
/// When the object's `+0x5C4` handle resolves and its flag word tests clear,
/// builds the position through `0x8012DE80`, two matrix products and
/// `0x8016F130`. Otherwise copies the object's `+0xAC` position directly.
///
/// # Original
/// - Ghidra: `FUN_8011F1D0` at `0x8011F1D0` (268 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011f1d0_FUN_8011f1d0.c`
///
/// # Arguments
/// * `out` - three-word destination position.
/// * `object` - actor whose `+0x5C4` handle and `+0xAC` position are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes three words to `out`; builds two matrix blocks on the stack.
///
/// # Safety
/// `out` must be writable for three words and `object` must be live.
///
/// # Confidence
/// medium - the two branches and every write are literal; the callee
/// `0x8012DE80` is passed two arguments and its role is inferred from the
/// surrounding position math.
pub unsafe fn da_ice_calc_carry_pos(out: usize, object: usize) {
    let zero = read_f32(W103_R2_5B54) as f64;
    let handle = platform::call1(
        W103_FUN_8005F900,
        DaIce::at(object).unk_5c4(),
    );
    let flagged = platform::call2(W103_FUN_80056CF0, handle, 4);
    if flagged == 0 {
        let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
        platform::call2(
            W103_FUN_8012DE80,
            position.as_mut_ptr() as u32,
            handle,
        );
        let mut first = crate::platform::GuestLocal::new( [0u8; 0x34]);
        w103_call_f64x3_u32(
            W103_FUN_801C0BD0,
            position[0] as f64,
            position[1] as f64,
            position[2] as f64,
            first.as_mut_ptr() as u32,
        );
        let base = platform::call1(W103_FUN_80056E30, handle);
        platform::call3(
            W103_FUN_801C0540,
            first.as_ptr() as u32,
            base + 0x108,
            first.as_ptr() as u32,
        );
        let mut second = crate::platform::GuestLocal::new( [0u8; 0x30]);
        w103_call_f64x3_u32(
            W103_FUN_801C0BD0,
            zero,
            zero,
            zero,
            second.as_mut_ptr() as u32,
        );
        platform::call3(
            W103_FUN_801C0540,
            first.as_ptr() as u32,
            second.as_ptr() as u32,
            first.as_ptr() as u32,
        );
        let mut result = crate::platform::GuestLocal::new( [0u32; 3]);
        platform::call2(
            W103_FUN_8016F130,
            first.as_ptr() as u32,
            result.as_mut_ptr() as u32,
        );
        crate::game::layouts::RecDaIceCalcCarryPosOut::at(out as usize).set_x( result[0]);
        crate::game::layouts::RecDaIceCalcCarryPosOut::at(out as usize).set_y( result[1]);
        crate::game::layouts::RecDaIceCalcCarryPosOut::at(out as usize).set_z( result[2]);
    } else {
        crate::game::layouts::RecDaIceCalcCarryPosOut::at(out as usize).set_x( crate::game::layouts::RecDaIceCalcCarryPosObject::at(object as usize).pos());
        crate::game::layouts::RecDaIceCalcCarryPosOut::at(out as usize).set_y( crate::game::layouts::RecDaIceCalcCarryPosObject::at(object as usize).unk_b0());
        crate::game::layouts::RecDaIceCalcCarryPosOut::at(out as usize).set_z( crate::game::layouts::RecDaIceCalcCarryPosObject::at(object as usize).unk_b4());
    }
}

/// Tests the pads' `+0x148` quads against the balloon's X band.
///
/// The band is `[+0xAC - h, +0xAC + h]` with `h = 0.5 * +0x5B4`, and the Y
/// limit is `+0xB0 + +0x5B8`. For each pad `0..3` that is active in the
/// `r13 - 0x59D8` bit byte, the quad at `player + 0x148` is measured with
/// `0x8008C550` (left edge) and `0x8008C530` (right edge). The order of the
/// four measurements is preserved, including the repeated pair.
///
/// # Original
/// - Ghidra: `FUN_8011C750` at `0x8011C750` (348 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011c750_FUN_8011c750.c`
///
/// # Arguments
/// - `this`: balloon actor with `+0xAC`, `+0xB0`, `+0x5B4` and `+0x5B8`.
///
/// # Returns
/// `1` when a pad quad satisfies all four bounds, otherwise `0`.
///
/// # Side effects
/// Four quad-edge reads per active pad; no stores.
///
/// # Safety
/// The pad records returned by `0x8005FB90` must be live and carry a
/// `+0x148` quad with an owner.
///
/// # Confidence
/// medium - the bit gate, the bounds and the four comparisons are literal; the
/// export prints the same receiver for all four edge calls, which is reproduced.
pub unsafe fn da_ice_check_player_in(this: usize) -> u32 {
    let half = read_f32(R2_5B5C_HALF);
    let half_width = crate::game::layouts::DaIce::at(this as usize).unk_5b4() * half;
    let min_x = crate::game::layouts::DBaseActor::at(this as usize).pos().x() - half_width;
    let max_x = crate::game::layouts::DBaseActor::at(this as usize).pos().x() + half_width;
    let base_y = crate::game::layouts::DBaseActor::at(this as usize).pos().y();
    let max_y = base_y + crate::game::layouts::DaIce::at(this as usize).unk_5b8();
    for pad in 0..4u32 {
        let player = platform::call1(W101_FUN_8005FB90, pad);
        if player == 0 {
            continue;
        }
        if platform::read_u8(W106_SDA_59D8_PAD_BITS) & (1u64 << ((pad & 0xFF) & 63)) as u8 == 0 {
            continue;
        }
        let record = player as usize + 0x148;
        let left = call_u32_f64(W106_FUN_8008C550, record as u32);
        let right = call_u32_f64(W106_FUN_8008C530, record as u32);
        let left_again = call_u32_f64(W106_FUN_8008C550, record as u32);
        let right_again = call_u32_f64(W106_FUN_8008C530, record as u32);
        if !(left > max_x as f64)
            && !(right < min_x as f64)
            && !(right_again > max_y as f64)
            && !(left_again < base_y as f64)
        {
            return 1;
        }
    }
    0
}

/// Is there ground inside the ice block? Tests points `16.0` apart across it.
///
/// Starting at `+0xB0 + +0x5B8 - 4.0` and stepping down by `16.0`, each row
/// probes the X range `+0xAC +- (0.5 * +0x5B4 - 4.0)` in `16.0` steps and then
/// the right edge once more. Any non-zero `0x800709C0` result returns `1`.
/// After the rows, the bottom edge `+0xB0 + 4.0` is swept the same way.
///
/// # Original
/// - Ghidra: `FUN_8011C8B0` at `0x8011C8B0` (472 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011c8b0_FUN_8011c8b0.c`
///
/// # Arguments
/// - `this`: balloon actor with `+0xAC`, `+0xB0`, `+0x5B4`, `+0x5B8`, the
///   collider layer `+0x38F` and the table selector `+0x391`.
///
/// # Returns
/// `1` when any probe reports a contact, otherwise `0`.
///
/// # Side effects
/// Up to `0x800709C0` calls in the dozens; no stores.
///
/// # Safety
/// `this` must be live and `+0x391` must index the `0x8042BB18` byte table.
///
/// # Confidence
/// high - every loop bound, step and comparison is literal.
pub unsafe fn da_ice_check_bg_in(this: usize) -> u32 {
    let step = read_f32(W106_R2_5B24_SIXTEEN);
    let half = read_f32(R2_5B5C_HALF);
    let inset = read_f32(R2_5B28_FOUR);
    let bottom = crate::game::layouts::DBaseActor::at(this as usize).pos().y() + inset;
    let layer = crate::game::layouts::DActor::at(this as usize).layer() as u32;
    let selector = crate::game::layouts::GlbW106TblAt8042bb18::at(W106_TBL_8042BB18 as usize).unk_0(crate::game::layouts::RecDaIceCheckBgInThis::at(this as usize).unk_391() as usize);
    let table = selector as u32;
    let mut y = crate::game::layouts::DBaseActor::at(this as usize).pos().y() + crate::game::layouts::DaIce::at(this as usize).unk_5b8() - inset;
    while bottom < y {
        let half_width = half * crate::game::layouts::DaIce::at(this as usize).unk_5b4() - inset;
        let right = crate::game::layouts::DBaseActor::at(this as usize).pos().x() + half_width;
        let mut x = crate::game::layouts::DBaseActor::at(this as usize).pos().x() - half_width;
        while x < right {
            if w106_call_f64_f64_u32_u32_u32_ret(
                W106_FUN_800709C0,
                x as f64,
                y as f64,
                layer,
                table,
                0x819,
            ) != 0
            {
                return 1;
            }
            x += step;
        }
        if w106_call_f64_f64_u32_u32_u32_ret(
            W106_FUN_800709C0,
            right as f64,
            y as f64,
            layer,
            table,
            0x819,
        ) != 0
        {
            return 1;
        }
        y -= step;
    }
    let half_width = half * crate::game::layouts::DaIce::at(this as usize).unk_5b4() - inset;
    let right = crate::game::layouts::DBaseActor::at(this as usize).pos().x() + half_width;
    let mut x = crate::game::layouts::DBaseActor::at(this as usize).pos().x() - half_width;
    loop {
        if !(x < right) {
            return w106_call_f64_f64_u32_u32_u32_ret(
                W106_FUN_800709C0,
                right as f64,
                bottom as f64,
                layer,
                table,
                0x819,
            );
        }
        if w106_call_f64_f64_u32_u32_u32_ret(
            W106_FUN_800709C0,
            x as f64,
            bottom as f64,
            layer,
            table,
            0x819,
        ) != 0
        {
            return 1;
        }
        x += step;
    }
}

/// Samples the ground height under the balloon's X/Z box.
///
/// The height probe is `0x800757B0(x, +0xB0 + 10.0, layer, 1, -1)`. It is run
/// every `8.0` along the X band `+0xAC +- (0.5 * +0x5B4 - 4.0)` and once more at
/// the right edge; each sample starts at the `-3.0e7` sentinel and is replaced
/// by the probe output on a hit. The highest sample that is still at or below
/// `+0xB0 + 10.0` becomes the result, and it is published only when it is above
/// `+0xB0 - 1.0`.
///
/// # Original
/// - Ghidra: `FUN_8011CA90` at `0x8011CA90` (484 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011ca90_FUN_8011ca90.c`
///
/// # Arguments
/// - `this`: balloon actor with `+0xAC`, `+0xB0`, `+0xB4`, `+0x5B4` and
///   `+0x38F`.
/// - `out`: receives the chosen ground height when the function returns `true`.
///
/// # Returns
/// `true` when a sample above `+0xB0 - 1.0` was found.
///
/// # Side effects
/// Up to 42 `0x800757B0` calls and one conditional float store.
///
/// # Safety
/// `this` and the out pointer must be live; the collector must be readable.
///
/// # Confidence
/// high - the sentinel, the step, the include/exclude bounds and the store are
/// literal; the 42-float export buffer is modelled as a 64-float array.
pub unsafe fn da_ice_calc_land_line(this: usize, out: usize) -> bool {
    let step = read_f32(R2_5B4C_EIGHT);
    let sentinel = read_f32(W106_R2_5B1C_NEG3E7);
    let zero = read_f32(R2_5B54_ZERO);
    let half_width = read_f32(R2_5B5C_HALF) * crate::game::layouts::DaIce::at(this as usize).unk_5b4() - read_f32(R2_5B28_FOUR);
    let y = read_f32(W106_R2_5B20_TEN) + crate::game::layouts::DBaseActor::at(this as usize).pos().y();
    let right = crate::game::layouts::DBaseActor::at(this as usize).pos().x() + half_width;
    let layer = crate::game::layouts::DActor::at(this as usize).layer() as u32;
    let z = crate::game::layouts::DBaseActor::at(this as usize).pos().z();
    let mut samples = [0f32; 64];
    let mut count = 0usize;
    let mut x = crate::game::layouts::DBaseActor::at(this as usize).pos().x() - half_width;
    while x < right {
        let mut position = crate::platform::GuestLocal::new( [x, y, z]);
        let mut ground = crate::platform::GuestLocal::new( zero);
        let hit = platform::call5(
            W102_FUN_800757B0,
            position.as_mut_ptr() as u32,
            ((ground.as_mut_ptr() as *mut f32)) as u32,
            layer,
            1,
            0xFFFF_FFFF,
        );
        samples[count] = sentinel;
        if hit != 0 {
            samples[count] = *ground;
        }
        count += 1;
        x += step;
    }
    {
        let mut position = crate::platform::GuestLocal::new( [right, y, z]);
        let mut ground = crate::platform::GuestLocal::new( zero);
        let hit = platform::call5(
            W102_FUN_800757B0,
            position.as_mut_ptr() as u32,
            ((ground.as_mut_ptr() as *mut f32)) as u32,
            layer,
            1,
            0xFFFF_FFFF,
        );
        samples[count] = sentinel;
        if hit != 0 {
            samples[count] = *ground;
        }
        count += 1;
    }
    let mut best = sentinel as f64;
    let ceiling = y as f64;
    for sample in samples.iter().take(count) {
        let value = *sample as f64;
        if best < value && value <= ceiling {
            best = value;
        }
    }
    let found = ((crate::game::layouts::DBaseActor::at(this as usize).pos().y() - read_f32(R2_5B68_ONE)) as f64) < best;
    if found {
        write_f32(out, best as f32);
    }
    found
}

/// Advances the ice object's spin phase while its `+0x614` state is `5`.
///
/// In state `5` the two halfwords at `+0x5E0`/`+0x5E2` step by `0x180` and by
/// the new `+0x5E0` value, `+0x5E0` is clamped to `0x5000`, and the phase is
/// converted through the `GQR3` unsigned-16-bit load, scaled by `1/256`, passed
/// through `0x80237BD0`, and written to `+0x104` as `768.0 * result`. The
/// `+0x5E4` halfword is converted through the signed 32-bit double idiom and
/// multiplied by the same result. In every other state the float at `+0x59C`
/// moves by `-1.0`, or by `+1.0` when bit `2` of `r13 - 0x5480` is set.
///
/// # Original
/// - Ghidra: `FUN_8011D930` at `0x8011D930` (236 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011d930_FUN_8011d930.c`
///
/// # Arguments
/// - `this`: ice map object with `+0x104`, `+0x59C`, `+0x5E0`, `+0x5E2`,
///   `+0x5E4` and the state word `+0x614`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x5E0`, `+0x5E2`, `+0x59C`, `+0x104` and `+0x59C`.
///
/// # Safety
/// `this` must be live; `r13 - 0x5480` must be readable.
///
/// # Confidence
/// medium - the state gate, the clamps and the two conversions are literal;
/// `GQR3` is `0x00050005` (type `5`, unsigned 16-bit, scale `0`) as written by
/// `0x8025EEB0`/`0x802AB4F0`/`0x802C2750`, so the `psq_l` value is `(u16)`.
pub unsafe fn da_ice_shake(this: usize) {
    if (crate::game::layouts::DaIce::at(this as usize).unk_614() as i32) == 5 {
        let mut first = crate::game::layouts::DaIce::at(this as usize).unk_5e0().wrapping_add(0x180);
        if first > 0x5000 {
            first = 0x5000;
        }
        crate::game::layouts::DaIce::at(this as usize).set_unk_5e0(first);
        let mut second = crate::game::layouts::DaIce::at(this as usize).unk_5e2().wrapping_add(first);
        crate::game::layouts::DaIce::at(this as usize).set_unk_5e2(second);
        let phase = second as u16 as f64;
        let scaled = call_f64_f64(
            FUN_80237BD0,
            ((read_f32(R2_5AF8_INV256) as f64) * phase) as f32 as f64,
        );
        crate::game::layouts::DaIce::at(this as usize).set_unk_59c((crate::game::layouts::DaIce::at(this as usize).unk_59c() as f64 + scaled) as f32);
        let steps =
            signed_to_double(crate::game::layouts::DaIce::at(this as usize).unk_5e4() as i32, W106_R2_5AF0_BIAS) as f32 as f64;
        crate::game::layouts::DBaseActor::at(this as usize)
            .angle()
            .set_z(((steps as f32) * (scaled as f32)) as i32 as i16);
        return;
    }
    let direction = if platform::read_u32(W106_SDA_5480_FLAGS) & 2 == 0 {
        read_f32(R2_5AFC_NEG1)
    } else {
        read_f32(R2_5B68_ONE)
    };
    crate::game::layouts::DaIce::at(this as usize).set_unk_59c(crate::game::layouts::DaIce::at(this as usize).unk_59c() + direction);
}

/// Steps the ice object's halfword spin offset by a per-player amount.
///
/// The player returned by `0x80162590` carries a byte at `+0x480`; its low bit
/// selects one of the two signed halfword offsets at `0x802F4B20`-relative
/// `r2 - 0x5AE8` (`-512` or `+512`). The offset is added to `+0x5D0`, the sum is
/// converted through the `GQR3` unsigned-16-bit load and scaled by `1/256`,
/// `0x80237BD0` is applied, and `768.0 * result` is stored at `+0x104`.
///
/// # Original
/// - Ghidra: `FUN_8011DA30` at `0x8011DA30` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011da30_FUN_8011da30.c`
///
/// # Arguments
/// - `this`: ice map object with `+0x5D0` and `+0x104`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x5D0` and `+0x104`; calls `0x80162590` and `0x80237BD0`.
///
/// # Safety
/// `this` and the player record must be live.
///
/// # Confidence
/// medium - the offset table, the conversion, the `768.0` scale and both stores
/// are literal; `GQR3` is the unsigned-16-bit `0x00050005` value (see
/// [`da_ice_shake`]).
pub unsafe fn da_ice_calc_float_angle(this: usize) {
    let player = platform::call1(FUN_80162590, this as u32) as usize;
    let parity = (crate::game::layouts::RecDaIceCalcFloatAnglePlayer::at(player as usize).unk_480() & 1) as usize;
    let offset = platform::read_u16(W106_R2_5AE8_OFFSETS + parity * 2) as i16;
    let angle = crate::game::layouts::DaIce::at(this as usize).unk_5d0().wrapping_add(offset);
    crate::game::layouts::DaIce::at(this as usize).set_unk_5d0(angle);
    let scaled = call_f64_f64(
        FUN_80237BD0,
        ((read_f32(R2_5AF8_INV256) as f64) * (angle as u16 as f64)) as f32 as f64,
    );
    crate::game::layouts::DBaseActor::at(this as usize)
        .angle()
        .set_z((read_f32(W106_R2_5AE4_768) * scaled as f32) as i32 as i16);
}

/// Eases the ice object's spin speed and derives its two rotation rates.
///
/// The float at `+0x10C` moves toward the `+0x5C8` limit by the `+0x5CC` step,
/// without overshoot in either direction. The halfword at `+0x104` is then
/// converted through the `GQR3` unsigned-16-bit load, scaled by `1/256` and
/// passed to `0x80237BD0` (stored as `-(4.0 * speed) * result` at `+0xE8`) and
/// to `0x80237C40` (stored as `speed * result` at `+0xEC`). `+0xF0` is cleared
/// and `+0xE8` is finally offset by the `+0x5D8` easing produced by
/// `0x8015F480(0.0, 0.05, +0x5D8)`.
///
/// # Original
/// - Ghidra: `FUN_8011DAB0` at `0x8011DAB0` (252 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011dab0_FUN_8011dab0.c`
///
/// # Arguments
/// - `this`: ice map object with `+0x104`, `+0x10C`, `+0x5C8`, `+0x5CC`,
///   `+0x5D8`, `+0xE8`, `+0xEC` and `+0xF0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the speed and the three rotation values; calls `0x80237BD0`,
/// `0x80237C40` and `0x8015F480`.
///
/// # Safety
/// `this` must be live and `+0x5D8` writable.
///
/// # Confidence
/// medium - the clamp ladder, both trig calls and the three stores are literal;
/// `GQR3` is the unsigned-16-bit `0x00050005` value (see [`da_ice_shake`]) and
/// `0x8015F480` is called with the two doubles the export prints.
pub unsafe fn da_ice_calc_float_speed(this: usize) {
    let limit = crate::game::layouts::DaIce::at(this as usize).unk_5c8();
    let step = crate::game::layouts::DaIce::at(this as usize).unk_5cc();
    let mut speed = crate::game::layouts::DBaseActor::at(this as usize).forward_speed();
    if !(speed > limit) {
        if speed < limit {
            speed += step;
            crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed(speed);
            if limit <= speed {
                speed = limit;
                crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed(speed);
            }
        }
    } else {
        speed -= step;
        crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed(speed);
        if speed <= limit {
            speed = limit;
            crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed(speed);
        }
    }
    let actor = crate::game::layouts::DBaseActor::at(this);
    let phase = || read_f32(R2_5AF8_INV256) * actor.angle().z() as u16 as f32;
    let wave = call_f64_f64(FUN_80237BD0, phase() as f64);
    let magnitude = read_f32(R2_5B28_FOUR) * actor.forward_speed();
    actor
        .speed()
        .set_x(crate::platform::fmuls(-(magnitude as f64), wave));
    let wave = call_f64_f64(W106_FUN_80237C40, phase() as f64);
    let y = crate::platform::fmuls(actor.forward_speed() as f64, wave);
    actor.speed().set_z(read_f32(R2_5B54_ZERO));
    actor.speed().set_y(y);
    call_f64_f64_u32(
        0x8015_F470,
        read_f32(R2_5B54_ZERO) as f64,
        read_f32(R2_5AE0_0_05) as f64,
        (this + DaIce::OFFSET_UNK_5D8) as u32,
    );
    crate::game::layouts::DBaseActor::at(this as usize)
        .speed()
        .set_x(
            crate::game::layouts::DBaseActor::at(this as usize)
                .speed()
                .x()
                + crate::game::layouts::DaIce::at(this as usize).unk_5d8(),
        );
}

/// Advances the fall actor's `+0x5F0` sine motion and its `+0x5F8` contact
/// state.
///
/// The helper first starts the `+0x104` halfword ladder toward `0`, probes
/// the ground into `+0x5F4` and classifies the height delta into `+0x5F8`:
/// `1` (unchanged), `2` (rising) or `3` (falling). States `2`/`3` ease `+0xB0`
/// toward `ground - 0.5 * +0x5B8` with rate `r2 - 0x5A90` and then clamp it to
/// `ground - 0.3 * +0x5B8` while falling. State `1` advances the `+0x5F0`
/// halfword by `0x280` and writes `ground - 0.5 * +0x5B8 + gain * sin(angle/256)`
/// with `0x80237BD0`. The tail runs the `+0x1EC` collider query and either
/// reports contact state `2` with event `0x803756F8` or detaches through
/// `0x8011EBB0`.
///
/// # Original
/// - Ghidra: `FUN_80120310` at `0x80120310` (452 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80120310_FUN_80120310.c`
///
/// # Arguments
/// - `object`: WorldMap fall/splash actor with `+0xAC..+0xB8`, `+0x1EC`,
///   `+0x394`, `+0x5F0..+0x5F8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x104`, `+0x5F0`, `+0x5F4`, `+0x5F8`, `+0xB0` and `+0x5C0`; probes
/// the ground, calls the `+0x394` event slot and may call `0x8011EBB0`.
///
/// # Safety
/// `object`, its `+0x394` component and its `+0x1EC` collider must be live.
///
/// # Confidence
/// medium - the branch ladder, both easing calls and every store are literal.
/// The `unaff_GQR0`/`unaff_GQR3` blocks are discarded (`GQR0` is zero and
/// `GQR3` is `0x00050005`, see the module notes); the `r2 - 0x5A90`/
/// `r2 - 0x5A88` values are read from their SDA slots because only their
/// offsets are known.
pub unsafe fn da_ice_execute_state_float_wait(object: usize) {
    platform::call3(
        W108_FUN_8015F4F0,
        (object + DBaseActor::OFFSET_ANGLE + 4) as u32,
        0,
        0x10,
    );
    let previous = crate::game::layouts::DaIce::at(object as usize).unk_5f4();
    w102_call_f64_f64_u32_u32(
        W102_FUN_80075270,
        crate::game::layouts::DBaseActor::at(object as usize)
            .pos()
            .x() as f64,
        crate::game::layouts::DBaseActor::at(object as usize)
            .pos()
            .y() as f64,
        crate::game::layouts::DActor::at(object as usize).layer() as u32,
        (object + DaIce::OFFSET_UNK_5F4) as u32,
    );
    let ground = crate::game::layouts::DaIce::at(object as usize).unk_5f4();
    let zero = read_f32(R2_5B54_ZERO);
    let delta = (ground - previous) as f64;
    let state = if delta > zero as f64 {
        2
    } else if delta < zero as f64 {
        3
    } else {
        1
    };
    crate::game::layouts::DaIce::at(object as usize).set_unk_5f8(state);
    let threshold = ground
        - read_f32(R2_5B5C_HALF) * crate::game::layouts::DaIce::at(object as usize).unk_5b8();
    if state == 2 || state == 3 {
        w102_ease(
            threshold as f64,
            read_f32(W108_R2_5A90) as f64,
            read_f32(R2_5B68_ONE) as f64,
            read_f32(R2_5AE0_0_05) as f64,
            object + DBaseActor::OFFSET_POS + 4,
        );
        let clamp = DaIce::at(object).unk_5f4()
            - read_f32(W102_R2_5A8C) * crate::game::layouts::DaIce::at(object as usize).unk_5b8();
        if delta < (zero as f64)
            && clamp
                < crate::game::layouts::DBaseActor::at(object as usize)
                    .pos()
                    .y()
        {
            crate::game::layouts::DBaseActor::at(object as usize)
                .pos()
                .set_y(clamp);
        }
    } else if state == 1 {
        let angle = crate::game::layouts::DaIce::at(object as usize)
            .unk_5f0()
            .wrapping_add(0x280);
        crate::game::layouts::DaIce::at(object as usize).set_unk_5f0(angle);
        let scaled = read_f32(R2_5AF8_INV256) as f64 * angle as f64;
        let wave = call_f64_f64(FUN_80237BD0, scaled as f32 as f64);
        crate::game::layouts::DBaseActor::at(object as usize)
            .pos()
            .set_y(threshold + (read_f32(W108_R2_5A88) as f64 * wave) as f32);
    }
    if platform::call2(W102_FUN_8006EF40, (object + DActor::OFFSET_BC) as u32, 0) == 0 {
        let mut contact = crate::platform::GuestLocal::<u32>::at_frame(0xc, 0u32);
        if platform::call2(
            W102_FUN_8011EE80,
            object as u32,
            (contact.as_mut_ptr() as *mut u32) as u32,
        ) != 0
            && *contact != 0
        {
            crate::game::layouts::DaIce::at(object as usize).set_unk_5c0(2);
            vcall1(
                object + DActorState::OFFSET_STATE_MGR,
                0x18,
                W102_DAT_803756F8 as u32,
            );
        }
    } else {
        platform::call1(0x8011_EBB0, object as u32);
    }
}

// ===========================================================================
// Wave 112: the last four entries of the `0x80120000` bucket.
//
// These are the four records waves 102 and 108 left untranslated. The
// instruction stream in `work/dol/main.elf` resolves each claimed blocker:
// the `0x8015F140` dead-band is a function-entry `lfs f4` that survives to the
// call, both player queries forward their incoming `r3` unchanged, and the two
// animation buffers are 12 bytes each and do not overlap. The bodies below
// follow the export's control flow exactly and name the recovered operands in
// their doc blocks.
// ===========================================================================

/// Drops the fall actor and posts its contact/landing response.
///
/// In plain English: while the actor's `+0xEC` drop value is negative, ease it
/// toward zero with the `0x8015F140` damper and snap it to zero once it is
/// within `0x802F5A48` of the target. Then run the two per-frame model hooks,
/// probe the ground at `+0xAC`/`+0xB0`, and either release the actor through
/// `0x80162590`/`0x80162510` when it has sunk below the probe, or report the
/// landing through `0x8011EB00` when the vertical speed is significant and the
/// `+0x1EC` collider query succeeds.
///
/// # Original
/// - Ghidra: `FUN_80121280` at `0x80121280` (264 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80121280_FUN_80121280.c`
///
/// # Arguments
/// - `object`: WorldMap fall/splash actor with `+0xAC`, `+0xB0`, `+0xE8`,
///   `+0xEC`, `+0x348`, `+0x38D`, `+0x38F`, `+0x5B8` and the `+0x1EC`
///   collider.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xEC` and the one-word ground probe; runs `0x8006CD90`,
/// `0x8006CD40`, `0x80075270` and one of the two release paths.
///
/// # Safety
/// `object` must be live for `0x5BC` bytes and the `+0x1EC` collider must be
/// a live height-field record.
///
/// # Confidence
/// medium - every comparison, store and call is literal. The C export omits
/// the fourth `0x8015F140` operand because the value is already in `f4`; the
/// instruction stream loads it once at `0x80121288` from the `r2 - 0x5B54`
/// slot (`0.0`), and no later instruction overwrites `f4` before the call, so
/// the dead-band is recovered rather than guessed. The `r2 - 0x5A3C` /
/// `-0x5A8C` / `-0x5A94` / `-0x5A48` slots keep their offsets as names because
/// their `f32` values live in `main.elf`'s `.sdata2`.
pub unsafe fn da_ice_execute_state_yogan_dive(object: usize) {
    let zero = read_f32(R2_5B54_ZERO);
    if crate::game::layouts::DBaseActor::at(object as usize).speed().y() < zero
        && w102_ease(
            read_f32(W102_R2_5A3C) as f64,
            read_f32(W102_R2_5A8C) as f64,
            read_f32(W102_R2_5A94) as f64,
            zero as f64,
            object + DBaseActor::OFFSET_SPEED + 4,
        ) < read_f32(W102_R2_5A48) as f64
    {
        crate::game::layouts::DBaseActor::at(object as usize).speed().set_y(read_f32(W102_R2_5A3C));
    }
    platform::call1(FUN_8006CD90, object as u32);
    platform::call1(FUN_8006CD40, object as u32);
    let mut probe = crate::platform::GuestLocal::new( [read_f32(R2_5B54_ZERO); 1]);
    let contact = w102_call_f64_f64_u32_u32(
        W102_FUN_80075270,
        crate::game::layouts::DBaseActor::at(object as usize).pos().x() as f64,
        crate::game::layouts::DBaseActor::at(object as usize).pos().y() as f64,
        crate::game::layouts::DActor::at(object as usize).layer() as u32,
        probe.as_mut_ptr() as u32,
    );
    if contact == 0 && crate::game::layouts::DBaseActor::at(object as usize).pos().y() + crate::game::layouts::DaIce::at(object as usize).unk_5b8() < probe[0] {
        // observed: r3 still holds the 0x80162590 result when 0x80162510 is
        // called, so the owner is the release target.
        let owner = platform::call1(FUN_80162590, object as u32);
        if owner == 0 {
            return;
        }
        platform::call1(FUN_80162510, owner);
        return;
    }
    if read_f32(W102_R2_5A48) < crate::game::layouts::DBaseActor::at(object as usize).speed().x().abs()
        && platform::call2(FUN_8006FA40, (object + DActor::OFFSET_BC) as u32, 0) != 0
    {
        platform::call3(
            FUN_8011EB00,
            object as u32,
            (crate::game::layouts::DActor::at(object as usize).facing() ^ 1) as u32,
            (crate::game::layouts::DActor::at(object as usize).owner_player() as u8) as i8 as u32,
        );
    }
}
