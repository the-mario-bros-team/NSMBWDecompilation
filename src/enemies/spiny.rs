//! daEnTogezo_c: the Spiny (Togezo) enemy in src/enemies/spiny.rs; its finalise step seeds the collision set and the body sensors.
//! Its Hold_Jugem state (held by a Jugem cloud) is registered in register_togezo_states with callback s_f_state_virtual_id_da_en_togezo_destruct.
//! The same file also holds the Tekkyu actor (daEnTogeTekkyu_c, 0x9E0 bytes, vtable 0x80B694BC): alloc_toge_tekkyu_actor builds it, and togezo_init_by_variant_80b147d0 sets up its four variants.
//! togezo_copy_position_and_angle_from_linked_actor_80b14c70 and togezo_is_not_hold_jugem_state_80b14f70 are Tekkyu methods that copy a partner's position or test its state name.
//! Start at da_en_togezo_finalize_state_hold_jugem for the Spiny setup and togezo_init_by_variant_80b147d0 for the Tekkyu variants.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::enemies::*;

/// Module data at `0x80B3_21A8`.
const DATA_80B321A8: usize = 0x80B3_21A8;
/// Module data at `0x80B3_21AC`.
const DATA_80B321AC: usize = 0x80B3_21AC;
/// Module data at `0x80B3_21B0`.
const DATA_80B321B0: usize = 0x80B3_21B0;
/// Module data at `0x80B7_8E78`.
const DATA_80B78E78: usize = 0x80B7_8E78;
/// Module data at `0x80B7_8E78`.
const CLIP_80B78E78: u32 = 0x80B7_8E78;
/// Module data at `0x802E_E810`.
const DATA_802EE810: usize = 0x802E_E810;
/// Module data at `0x802E_E814`.
const DATA_802EE814: usize = 0x802E_E814;
/// Module data at `0x802E_E818`.
const DATA_802EE818: usize = 0x802E_E818;
/// Module data at `0x802E_E81C`.
const DATA_802EE81C: usize = 0x802E_E81C;
/// Module data at `0x802E_E820`.
const DATA_802EE820: usize = 0x802E_E820;
/// Module data at `0x802E_E821`.
const DATA_802EE821: usize = 0x802E_E821;
/// Module data at `0x802E_E824`.
const DATA_802EE824: usize = 0x802E_E824;
/// Module data at `0x802E_E828`.
const DATA_802EE828: usize = 0x802E_E828;
/// Module data at `0x802E_E82C`.
const DATA_802EE82C: usize = 0x802E_E82C;
/// Module data at `0x802E_E830`.
const DATA_802EE830: usize = 0x802E_E830;
/// Module data at `0x802E_E7A0`.
const DATA_802EE7A0: usize = 0x802E_E7A0;
/// Module data at `0x8042_B6B0`.
const TABLE_8042B6B0: usize = 0x8042_B6B0;
/// Module data at `0x8035_3CA8`.
const CLIP_80353CA8: u32 = 0x8035_3CA8;
/// Module data at `0x802E_E7E0`.
const DATA_802EE7E0: usize = 0x802E_E7E0;
/// Module data at `0x8035_39E4`.
const CLIP_803539E4: u32 = 0x8035_39E4;
use crate::game::layouts::{DActor, DBaseActor, DaEnTogezo, SpinySource};
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_0: usize = DATA_80B321A8;
const F_6: usize = DATA_80B321AC;
const F_1940: usize = DATA_80B321B0;
const STATE_HOLD_JUGEM: u32 = 0x80B7_8E78;
const STR_DA_EN_TOGEZO_C_STATE_ID_HOLD_JUGEM: u32 = 0x80B6_9804;
const STATE_HOLD_JUGEM_2: usize = DATA_80B78E78;
const STATE_HOLD_JUGEM_3: u32 = CLIP_80B78E78;


/// Finalises the Spiny's hold state: loads the collision record into the actor, creates the
/// collision set and the three sensor objects, sets the two collision-control floats and the body's
/// z position, and forces the three animation scale words negative.
///
/// # Original
/// - Ghidra: `FUN_80b14db0` at `0x80B14DB0` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b14db0_FUN_80b14db0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor whose `+0x5F0` rotation record is overwritten.
///
/// # Side effects
/// Copies the constant record at `0x802EE810` field by field into
/// `+0x5F0..+0x610` (the gaps at `+0x602` and `+0x60E` are padding), runs the
/// attitude helper pair at `+0x148`, stores `0x80B321A8`/`0x80B321AC` at
/// `+0x168`, ORs `0x80000000` into the three scale words at `+0x614`,
/// `+0x620` and `+0x630`, builds the animator at `+0x1EC` and sets `+0xB4`.
///
/// # Safety
/// `this` must be a live actor; the constant record must be mapped.
///
/// # Confidence
/// high - every offset, global and call is literal; only the meaning of the
/// constant record is unknown.
pub unsafe fn da_en_togezo_finalize_state_hold_jugem(this: usize) {
    let toge = DaEnTogezo::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    // observed: a packed constant record - word, word, word, word, byte, byte,
    // word, word, half-word, word - with two bytes of padding.
    platform::write_u32(toge.collision_desc_addr() as usize, platform::read_u32(DATA_802EE810));
    platform::write_u32(this + DaEnTogezo::OFFSET_COLLISION_DESC + 4, platform::read_u32(DATA_802EE814));
    platform::write_u32(this + DaEnTogezo::OFFSET_COLLISION_DESC + 8, platform::read_u32(DATA_802EE818));
    platform::write_u32(this + DaEnTogezo::OFFSET_COLLISION_DESC + 12, platform::read_u32(DATA_802EE81C));
    platform::write_u8(this + DaEnTogezo::OFFSET_COLLISION_DESC + 16, platform::read_u8(DATA_802EE820));
    platform::write_u8(this + DaEnTogezo::OFFSET_COLLISION_DESC + 17, platform::read_u8(DATA_802EE821));
    platform::write_u32(this + DaEnTogezo::OFFSET_COLLISION_DESC + 20, platform::read_u32(DATA_802EE824));
    platform::write_u32(this + DaEnTogezo::OFFSET_COLLISION_DESC + 24, platform::read_u32(DATA_802EE828));
    platform::write_u16(this + DaEnTogezo::OFFSET_COLLISION_DESC + 28, platform::read_u16(DATA_802EE82C));
    platform::write_u32(this + DaEnTogezo::OFFSET_COLLISION_DESC + 32, platform::read_u32(DATA_802EE830));

    call3(
        D_CC_SET,
        act.cc().addr,
        this as u32,
        toge.collision_desc_addr(),
    );
    call1(D_CC_ENTRY, act.cc().addr);

    act.cc().set_unk_20(ro_f32(F_0));
    act.cc().set_unk_24(ro_f32(F_6));

    let first = platform::read_u32(toge.bc_sensor_2_addr() as usize) | 0x8000_0000;
    let second = platform::read_u32(toge.bc_sensor_1_addr() as usize) | 0x8000_0000;
    let third = platform::read_u32(toge.bc_sensor_3_addr() as usize) | 0x8000_0000;
    platform::write_u32(toge.bc_sensor_2_addr() as usize, first);
    platform::write_u32(toge.bc_sensor_1_addr() as usize, second);
    platform::write_u32(toge.bc_sensor_3_addr() as usize, third);

    call5(
        D_BC_SET,
        act.bc().addr,
        this as u32,
        toge.bc_sensor_1_addr(),
        toge.bc_sensor_2_addr(),
        toge.bc_sensor_3_addr(),
    );
    body.pos().set_z(ro_f32(F_1940));
}


/// Registers the Spiny's single state, Hold_Jugem, with its parameter block and callback.
///
/// # Original
/// - Ghidra: `FUN_80b150a0` at `0x80B150A0` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b150a0_FUN_80b150a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates one `fState` record and link node.
///
/// # Safety
/// Writable BSS/data and readable parameter block/name string.
///
/// # Confidence
/// high - one `daEnTogezo_c::StateID_Hold_Jugem` string.
pub unsafe fn register_togezo_states() {
    register_state(
        rel(0x80B7_8E68),
        rel(STATE_HOLD_JUGEM as usize),
        rel(STR_DA_EN_TOGEZO_C_STATE_ID_HOLD_JUGEM as usize), // StateID_Hold_Jugem
        rel(0x80B6_9828),
        rel(0x80B6_97E0),
        rel(0x80B1_51B0),
        None,
    );
}

/// Allocates and constructs one Tekkyu actor, sets up its model, animator, helper objects and
/// effect, and returns it (or 0 if the allocation fails).
///
/// # Original
/// - Ghidra: `FUN_80b146e0` at `0x80B146E0` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b146e0_FUN_80b146e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 on allocation failure.
///
/// # Side effects
/// Allocates heap memory, runs the base constructors, and makes one virtual
/// call on the helper object.
///
/// # Safety
/// Same requirements as [`alloc_crasher_actor`]; the virtual slot must be
/// callable.
///
/// # Confidence
/// high - allocation size, vtable stores and the virtual call are explicit.
pub unsafe fn alloc_toge_tekkyu_actor() -> usize {
    let base = call1(F_BASE_NW, 0x9E0) as usize;
    let togezo = DaEnTogezo::at(base as usize);
    if base != 0 {
        call1(FN_80037EF0, base as u32);
        platform::write_u32(base + VPTR, 0x8030_63F8);
        call1(D_HEAP_ALLOCATOR_CT, togezo.unk_7dc_addr());
        togezo.set_unk_7f8(0);
        call1(MDL_CT, togezo.unk_7fc_addr());
        call1(FANM_CT, (base + DaEnTogezo::OFFSET_UNK_83C) as u32);
        togezo.set_unk_83c(rel(0x80B3_30E0));
        togezo.set_unk_874(0);
        call1(SMDL_CT, togezo.unk_878_addr());
        togezo.set_unk_88c(0);
        call1(EFFECT_CT, (base + DaEnTogezo::OFFSET_UNK_89C) as u32);
        togezo.set_unk_9b0(0);
        togezo.set_unk_9b4(0);
        togezo.set_unk_9b8(0);
        togezo.set_unk_9b9(0);
        togezo.set_unk_9bc(0);
        togezo.set_unk_9c0(0);

        // 0x8032989C is the helper vtable (the export prints it as the signed
        // literal -0x7FCD6764). Slot +0x98 is then invoked with the helper as
        // its receiver.
        togezo.set_unk_89c(0x8032_989C);
        let helper_vtable = togezo.unk_89c() as usize;
        let slot = platform::read_u32(helper_vtable + vslot::M_EF_LEVEL_ONE_EFFECT_RESET) as usize;
        call1(slot, (base + DaEnTogezo::OFFSET_UNK_89C) as u32);

        platform::write_u32(base + VPTR, rel(0x80B6_94BC));
        togezo.set_unk_9d4(0);
    }
    base
}

/// State callback: runs the state object's destructor and, when the mode is positive, deletes the
/// object; returns the object.
///
/// # Original
/// - Ghidra: `FUN_80b151b0` at `0x80B151B0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b151b0_FUN_80b151b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` object; may be null.
/// * `mode` - positive values request the second engine call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and optionally `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a valid state object.
///
/// # Confidence
/// high - the callback shape is identical to the other translated tables.
pub unsafe fn s_f_state_virtual_id_da_en_togezo_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Tekkyu method that copies the position and facing of a partner actor, found by its stored
/// handle, into its own position and facing fields when the enable byte is set.
///
/// # Original
/// - Ghidra: `FUN_80b14c70` at `0x80B14C70` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b14c70_FUN_80b14c70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor with an enable byte at `+0x9D8` and a reference handle at
///   `+0x9D4`.
///
/// # Side effects
/// When the enable byte is set and `0x80162D00(handle)` returns an object,
/// copies that object's `+0x7F8..+0x800` triple to `+0xAC..+0xB4` and its
/// `+0x102` half-word to `+0x102`.
///
/// # Safety
/// `this` must be a live actor; the resolved object must be readable.
///
/// # Confidence
/// medium - every offset and the guard are literal; the meaning of `+0x9D4`
/// and `+0x9D8` is inferred.
pub unsafe fn togezo_copy_position_and_angle_from_linked_actor_80b14c70(this: usize) {
    let togezo = DaEnTogezo::at(this);
    if togezo.unk_9d8() != 0 {
        let source = call1(F_MANAGER_SEARCH_BASE_BY_ID, togezo.unk_9d4());
        if source != 0 {
            let source = source as usize;
            togezo.set_unk_ac(f32::from_bits(SpinySource::at(source as usize).unk_7f8()));
            togezo.set_unk_b0(SpinySource::at(source as usize).unk_7fc());
            togezo.set_unk_b4(SpinySource::at(source as usize).unk_800());
            togezo.set_unk_102(SpinySource::at(source as usize).unk_102());
        }
    }
}

/// Tekkyu method that asks its embedded state holder for its name and returns 1 when the name check
/// against the Hold_Jugem descriptor reports no match.
///
/// # Original
/// - Ghidra: `FUN_80b14f70` at `0x80B14F70` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b14f70_FUN_80b14f70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: object carrying the owner pointer at `+0x394`.
///
/// # Returns
/// `1` when the comparison result is zero, `0` otherwise.
///
/// # Side effects
/// Two indirect calls, one through `+0x28` of the owner's vtable and one
/// through `+0x14` of the name object's vtable.
///
/// # Safety
/// The owner and its name object must be live with readable vtables.
///
/// # Confidence
/// medium - the instruction sequence and the `clz` idiom are literal; the
/// vtable slot roles are inferred.
pub unsafe fn togezo_is_not_hold_jugem_state_80b14f70(this: usize) -> u32 {
    // `lwzu r12,0x394(r3)`: the state holder is embedded at `+0x394` and is
    // the call's `this`.
    let owner = this + crate::enemies::common_ag::STATE_MGR;
    let owner_vtable = platform::read_u32(owner) as usize;
    let get_name = platform::read_u32(owner_vtable + 0x28) as usize;
    let name_object = call1(get_name, owner as u32) as usize;
    let compare = call2(
        vmethod(name_object, 0, 0x14),
        name_object as u32,
        rel(STATE_HOLD_JUGEM_2) as u32,
    );
    (compare == 0) as u32
}

/// Forwards a deleting-destructor call to an interface sub-object at offset 0x18 of the given
/// object.
///
/// # Original
/// - Ghidra: `FUN_80b152d0` at `0x80B152D0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b152d0_FUN_80b152d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` this-adjust operand is modelled by `interface_call`.
///
/// # Confidence
/// low - the visible call is exact, but the callee's role is not established.
pub unsafe fn s_f_state_id_da_en_togezo_execute_state(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards a deleting-destructor call to an interface sub-object at offset 0x24 of the given
/// object.
///
/// # Original
/// - Ghidra: `FUN_80b15300` at `0x80B15300` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b15300_FUN_80b15300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` this-adjust operand is modelled by `interface_call`.
///
/// # Confidence
/// low - byte-identical to the sibling, same unresolved callee role.
pub unsafe fn s_f_state_id_da_en_togezo_finalize_state(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

// --- 127b.3 `0x80B147D0` `daEnTogeTekkyu_c` variant initialiser -------------

/// Initialises a Tekkyu actor for its variant (low two bits of its variant word): variants 0, 2 and
/// 3 install the collision set and the animation block and pick a side, variant 1 loads a different
/// block, and each variant plays one clip and sets its mode word; then it sets up the body set and
/// copies the x position into a float field.
///
/// # Original
/// - Ghidra: `FUN_80b147d0` at `0x80B147D0` (1184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b147d0_FUN_80b147d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnTogeTekkyu_c` actor; `+0x04` the variant word,
///   `+0x60` the vtable, `+0xAC` the x coordinate.
///
/// # Side effects
/// Writes `+0x5F0..+0x610`, `+0x614..+0x63C`, `+0x348`, `+0xE8`/`+0xEC`,
/// `+0x100`, `+0x238`, `+0x77C` and `+0x7C4`; installs and registers the
/// collision slot at `+0x148`; binds the segment record at `+0x1EC`; plays one
/// clip through vtable `+0xD4`.
///
/// # Safety
/// `this` must be a valid actor with a live vtable and collision slots.
///
/// # Confidence
/// high - four straight-line arms, both main.dol blocks and all four clip
/// addresses are literal in the stream. The tail store is a float copy of
/// `+0xAC` into `+0x238`, not a pointer store.
pub unsafe fn togezo_init_by_variant_80b147d0(this: usize) {
    let togezo = DaEnTogezo::at(this);
    let variant = togezo.unk_4() & 3;

    if variant == 0 {
        w145_copy_collision_descriptor(this);
        call3(
            D_CC_SET,
            togezo.unk_148_addr(),
            this as u32,
            togezo.collision_desc_addr(),
        );
        call1(D_CC_ENTRY, togezo.unk_148_addr());
        w145_copy_anim_block(this, DATA_802EE7A0);
        let side = call2(D_EN_GET_PL_L_RFLAG, this as u32, (this + DaEnTogezo::OFFSET_UNK_AC) as u32) as u8;
        togezo.set_unk_348(side);
        togezo.set_unk_7c4(0);
        togezo.set_unk_77c(1);
        togezo.set_unk_e8(read_f32(TABLE_8042B6B0 + ((side as usize) << 2 & 0x3FC)));
        let _ = w144_actor_vcall1(this as u32, 0xD4, CLIP_80353CA8);
    } else if variant == 1 {
        w145_copy_anim_block(this, DATA_802EE7E0);
        togezo.set_unk_7c4(0);
        togezo.set_unk_77c(2);
        let _ = w144_actor_vcall1(this as u32, 0xD4, rel(STATE_HOLD_JUGEM_3));
    } else if variant == 2 {
        w145_copy_collision_descriptor(this);
        call3(
            D_CC_SET,
            togezo.unk_148_addr(),
            this as u32,
            togezo.collision_desc_addr(),
        );
        call1(D_CC_ENTRY, togezo.unk_148_addr());
        w145_copy_anim_block(this, DATA_802EE7A0);
        let side = call2(D_EN_GET_PL_L_RFLAG, this as u32, (this + DaEnTogezo::OFFSET_UNK_AC) as u32) as u8;
        togezo.set_unk_348(side);
        togezo.set_unk_ec(ro_f32(F_0));
        togezo.set_unk_7c4(0);
        togezo.set_unk_77c(0);
        let _ = w144_actor_vcall1(this as u32, 0xD4, CLIP_803539E4);
    } else {
        w145_copy_collision_descriptor(this);
        call3(
            D_CC_SET,
            togezo.unk_148_addr(),
            this as u32,
            togezo.collision_desc_addr(),
        );
        call1(D_CC_ENTRY, togezo.unk_148_addr());
        w145_copy_anim_block(this, DATA_802EE7A0);
        let side = call2(D_EN_GET_PL_L_RFLAG, this as u32, (this + DaEnTogezo::OFFSET_UNK_AC) as u32) as u8;
        togezo.set_unk_348(side);
        togezo.set_unk_100(0x8000);
        togezo.set_unk_ec(ro_f32(F_0));
        togezo.set_unk_7c4(1);
        togezo.set_unk_77c(0);
        let _ = w144_actor_vcall1(this as u32, 0xD4, CLIP_803539E4);
    }

    call5(
        D_BC_SET,
        togezo.unk_1ec_addr(),
        this as u32,
        togezo.bc_sensor_1_addr(),
        togezo.bc_sensor_2_addr(),
        togezo.bc_sensor_3_addr(),
    );
    togezo.set_unk_238(togezo.unk_ac());
}

// --- 137c.5 `0x80B14D80` thrown-object request, factory id `0x39` -----------

/// Requests a new object from the actor factory (class 0x39) at the given position, with the mode
/// bits masked to a resource word, and returns it.
///
/// # Original
/// - Ghidra: `FUN_80b14d80` at `0x80B14D80` (28 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b14d80_FUN_80b14d80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `out`: the actor position the factory copies (`this + 0xAC` at the only
///   call site).
/// - `mode`: `(kind & 3) << 4 | 1` from the caller, masked here to `0x1113`.
///
/// # Returns
/// The spawned object that the caller stores at `+0x7F4`.
///
/// # Side effects
/// Tail-branches to `0x80064610(0x39, resource, out, 0, 0)`.
///
/// # Safety
/// `out` must point at the actor position and the factory must be callable.
///
/// # Confidence
/// high - seven literal instructions and a caller that is already translated.
pub unsafe fn forward_to_d_actor_construct_80b14d80(out: usize, mode: u32) -> usize {
    // observed: `andi. r0,r4,0x1113` / `ori r4,r0,0x8000`.
    let resource = (mode & 0x1113) | 0x8000;
    call5(D_ACTOR_CONSTRUCT, 0x39, resource, out as u32, 0, 0) as usize
}
