//! `daWmPakkun_c`: the Piranha Plant of the world map, 10 functions.
//!
//! Start at [`da_wm_pakkun_create_model`] (it loads the model resources). The fields are
//! typed by the [`DaWmPakkun`] view of guest memory
//! (`layouts/worldmap/daWmPakkun_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::WmByteCell;
use crate::game::layouts::{DaWmPakkun, FBase, Rec80793bc0Node};
use super::engine::*;

/// Data table at `0x807C_FF90`, indexed by `da_wm_pakkun_create_model`.
const TBL_807CFF90: usize = 0x807C_FF90;

/// Data table at `0x8081_B2EC`, indexed by `da_wm_pakkun_create_model`.
const TBL_8081B2EC: usize = 0x8081_B2EC;

/// `"pakkun_walk"`
const STR_PAKKUN_WALK: usize = 0x8081_B318;
/// `"g3d/pakkun_walk.brres"`
const STR_G3D_PAKKUN_WALK_BRRES: usize = 0x8081_B300;
/// `"character_SV"`
const STR_CHARACTER_SV: usize = 0x8081_B324;
/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_B338;


/// Builds the walking-piranha actor in caller-provided storage.
///
/// Installs the base vtable `0x8031BF68` at `+0x60`, initialises `+0x184`,
/// replaces the vtable with `0x8081B350`, installs the second vtable
/// `0x8081B448` with a back-pointer at `+0x6E8`/`+0x6EC`, initialises the
/// `+0x6F0` render block and the `+0x70C` motion holder, builds five 0x38-byte
/// elements at `+0x74C`, and clears `+0x864`.
///
/// # Original
/// - Ghidra: `FUN_80793030` at `0x80793030` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80793030_FUN_80793030.c`
///
/// # Arguments
/// * `object` - pre-allocated actor object.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Writes both vtables and runs four embedded constructors.
///
/// # Safety
/// `object` must point to writable storage of this class.
///
/// # Confidence
/// medium - every store is literal; `0x800F5FD0` is printed without its `this`
/// argument and `+0x864` is only known to be cleared here and set by the
/// loader.
pub unsafe fn da_wm_pakkun_ctor(object: usize) -> usize {
    let pakkun = DaWmPakkun::at(object);
    // observed: Ghidra drops the `this` argument of 0x800F5FD0.
    abi_call1!(D_WM_DEMO_ACTOR_CT, object);
    platform::write_u32(object + DaWmPakkun::OFFSET_VPTR, 0x8031_BF68);
    abi_call1!(0x800F_6F40, object + 0x184);
    platform::write_u32(object + DaWmPakkun::OFFSET_VPTR, crate::platform::rel(0x8081_B350));
    pakkun.set_unk_6e8(crate::platform::rel(0x8081_B448));
    pakkun.set_unk_6ec(object as u32);
    // unknown: 0x80069020 initialises the +0x6F0 render block.
    abi_call1!(D_HEAP_ALLOCATOR_CT, pakkun.heap_allocator_addr());
    // unknown: 0x80169CD0 initialises the +0x70C motion holder.
    abi_call1!(MDL_CT, pakkun.model_addr());
    abi_call5!(CONSTRUCT_ARRAY, object + 0x74C, crate::platform::rel(0x806F_0060u32), crate::platform::rel(0x8064_B270u32), 0x38, 5);
    pakkun.set_unk_864(0);
    object
}


/// Releases the walking-piranha actor and optionally its storage.
///
/// Destroys the five-element array at `+0x74C`, the motion holder at `+0x70C`
/// and the render block at `+0x6F0`, runs the base destructor `0x800F74A0`,
/// and calls the allocator free `0x80162920` when `free > 0`.
///
/// # Original
/// - Ghidra: `FUN_80793110` at `0x80793110` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80793110_FUN_80793110.c`
///
/// # Arguments
/// * `this` - actor to destroy, or null.
/// * `free` - positive to release the object storage.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Frees the array elements, the two holders and possibly the object.
///
/// # Safety
/// `this` must be null or a live actor; the allocator must be initialised.
///
/// # Confidence
/// high - all four callees, the guard and the free condition are literal.
pub unsafe fn da_wm_pakkun_dtor(this: usize, free: i32) -> usize {
    let pakkun = DaWmPakkun::at(this);
    if this != 0 {
        abi_call4!(0x802D_CA98, this + 0x74C, crate::platform::rel(0x8064_B270u32), 0x38, 5);
        abi_call2!(MDL_DT, pakkun.model_addr(), 0xFFFF_FFFF);
        abi_call2!(D_HEAP_ALLOCATOR_DT, pakkun.heap_allocator_addr(), 0xFFFF_FFFF);
        abi_call2!(0x800F_74A0, this, 0);
        if free > 0 {
            abi_call1!(F_BASE_DL, this);
        }
    }
    this
}

/// Loads `g3d/pakkun_walk.brres` and its five walk animations.
///
/// Opens the `+0x6F0` render block, stores the archive handle at `+0x864`,
/// binds the `pakkun_walk` model into the `+0x70C` animation, then for each of
/// five entries binds the pane from `0x8081B2EC[i]` into the 0x38-byte array
/// at `+0x74C`, writes the byte from `0x807CFF90` into `+0x780 + i * 0x38`,
/// applies the float setter and finally loads `character_SV`.
///
/// # Original
/// - Ghidra: `FUN_807932f0` at `0x807932F0` (344 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807932f0_FUN_807932f0.c`
///
/// # Arguments
/// * `this` - live actor; Ghidra prints no parameters and recovers the object
///   through the `0x802DCD64` register-save thunk.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates the archive and six NW4R sub-objects and writes `+0x6F0`,
/// `+0x70C`, `+0x74C`, `+0x780` bytes, `+0x864` and the model at `+0x00`.
///
/// # Safety
/// `this` must be a constructed actor and the resource manager at `G_RES_MNG`
/// must be initialised.
///
/// # Confidence
/// medium - the stride, count, name table and byte table are literal; the
/// `0x8023A0B0` pane-name pointer table at `0x8081B2EC` is opaque and the
/// callees are unnamed NW4R helpers.
pub unsafe fn da_wm_pakkun_create_model(this: usize) {
    let pakkun = DaWmPakkun::at(this);
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        pakkun.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20
    );
    let archive = abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(STR_PAKKUN_WALK),
        crate::platform::rel(STR_G3D_PAKKUN_WALK_BRRES)
    );
    pakkun.set_unk_864(archive);
    let model = crate::platform::GuestLocal::new( abi_call2!(RES_FILE_GET_RES_MDL, this + 0x864, crate::platform::rel(STR_PAKKUN_WALK)));
    abi_call6!(
        MDL_CREATE,
        pakkun.model_addr(),
        (model.as_ptr() as *const u32) as u32,
        pakkun.heap_allocator_addr(),
        0x20,
        1,
        0
    );
    for index in 0..5usize {
        let animation = this + 0x74C + index * 0x38;
        let mut clip = crate::platform::GuestLocal::new( abi_call2!(
            RES_FILE_GET_RES_ANM_CHR,
            this + 0x864,
            platform::read_u32(crate::platform::rel(TBL_8081B2EC) + index * 4) // observed: pane names
        ));
        let mut pair = crate::platform::GuestLocal::new( [*model, *clip]);
        abi_call5!(
            ANM_CHR_CREATE,
            animation,
            (pair.as_mut_ptr().add(0) as *mut u32) as u32,
            (clip.as_mut_ptr() as *mut u32) as u32,
            pakkun.heap_allocator_addr(),
            0
        );
        WmByteCell::at(this + DaWmPakkun::OFFSET_UNK_780 + index * 0x38).set_value(
            platform::read_u32(crate::platform::rel(TBL_807CFF90) + index * 4) as u8,
        );
        call_f32_u32(
            BANM_SET_RATE,
            platform::read_f32(crate::platform::rel(0x807D_0014)),
            animation as u32,
        );
    }
    vmethod1(this + 0x70C, 0x18, (this + 0x74C) as u32);
    abi_call1!(0x800F_2A30, pakkun.model_addr());
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, pakkun.heap_allocator_addr());
    abi_call5!(
        0x800F_6710,
        this,
        crate::platform::rel(STR_CHARACTER_SV),
        crate::platform::rel(STR_G3D_MODEL_BRRES),
        crate::platform::rel(STR_CHARACTER_SV),
        1
    );
}

/// Binds the piranha walk model table selected by the class nibble.
///
/// The low nibble of `+0x04` selects `0x8031BEFC` (0), `0x8031BF20` (1) or
/// `0x8031BF44` (2); any other value binds nothing. The animation is stepped
/// afterwards.
///
/// # Original
/// - Ghidra: `FUN_80793470` at `0x80793470` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80793470_FUN_80793470.c`
///
/// # Arguments
/// * `this` - actor whose `+0x04` word carries the class index.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May bind one of the three model tables, then steps the animation.
///
/// # Safety
/// `this` must be a live actor.
///
/// # Confidence
/// high - all three tables, masks and flags are literal.
pub unsafe fn init_piranha_by_kind_80793470(this: usize) {
    let fbase = FBase::at(this);
    match fbase.params() & 0xF {
        0 => {
            abi_call4!(0x800F_7560, this, 0x8031_BEFC, 0xFFFF_FFFF, 0);
        }
        1 => {
            abi_call4!(0x800F_7560, this, 0x8031_BF20, 0xFFFF_FFFF, 1);
        }
        2 => {
            abi_call4!(0x800F_7560, this, 0x8031_BF44, 0xFFFF_FFFF, 0);
        }
        _ => {}
    }
    abi_call1!(D_WM_ENEMY_INIT_EXEC, this);
}

/// Creates and attaches the piranha walk animation, returning its handle.
///
/// # Original
/// - Ghidra: `FUN_80793570` at `0x80793570` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80793570_FUN_80793570.c`
///
/// # Arguments
/// * `this` - object that owns the animation.
///
/// # Returns
/// The handle produced by `0x800F7DA0`, or zero.
///
/// # Side effects
/// On success calls `0x800F8AD0` and `0x800F8A80` with `this`.
///
/// # Safety
/// `this` must be a live object of this class.
///
/// # Confidence
/// medium - the guard and both follow-up calls are literal; `0x800F7DA0` is
/// printed without arguments, so its argument list is not recoverable.
pub unsafe fn d_model_play_base_do_walk(this: usize) -> i32 {
    // r3 = this (0x80793588).
    let handle = platform::call1(D_WM_ENEMY_DO_WALK, this as u32) as i32;
    if handle != 0 {
        abi_call1!(0x800F_8AD0, this);
        abi_call1!(D_WM_ENEMY_DELETE_SOUND, this);
    }
    handle
}

/// Resets the piranha walk animation counters to state 1.
///
/// # Original
/// - Ghidra: `FUN_80793630` at `0x80793630` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80793630_FUN_80793630.c`
///
/// # Arguments
/// * `this` - live actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `1` to `+0x6C8` and `+0x6CC` and runs one unnamed helper.
///
/// # Safety
/// `this` must be live with those fields writable.
///
/// # Confidence
/// medium - both stores are literal; `0x800F84C0` is printed with no
/// arguments, so its role is inferred.
pub unsafe fn reset_walk_anim_counters_80793630(this: usize) {
    let pakkun = DaWmPakkun::at(this);
    platform::call1(0x800F_84C0, this as u32);
    pakkun.set_unk_6c8(1);
    pakkun.set_unk_6cc(1);
}

/// Returns the shared clip constant at `0x807D000C`.
///
/// # Original
/// - Ghidra: `FUN_807939d0` at `0x807939D0` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807939d0_FUN_807939d0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The single-precision value stored at `0x807D000C`.
///
/// # Safety
/// None; the constant lives in the REL's read-only data.
///
/// # Confidence
/// medium - the load is literal; Ghidra prints the result as `double` because
/// the type is unknown, but the consumer at `0x807939E0` passes it as `f32`.
pub unsafe fn get_global_807d000c_807939d0() -> f32 {
    platform::read_f32(crate::platform::rel(0x807D_000C))
}

/// Rebuilds the two animation objects at `+0x70C` and `+0x784`.
///
/// # Original
/// - Ghidra: `FUN_807939e0` at `0x807939E0` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807939e0_FUN_807939e0.c`
///
/// # Arguments
/// * `this` - live actor with the `+0x70C` and `+0x784` animation holders.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resets `+0x70C` with `0x80168520`, copies the `+0x784` pose through the
/// virtual slot `+0x18`, and applies the shared rates `0x807D001C` and
/// `0x807D0014` to both holders.
///
/// # Safety
/// Both holders must be initialised live NW4R animation objects.
///
/// # Confidence
/// medium - the calls, slots and constants are literal; the virtual slot
/// meaning is inferred from the surrounding pair of rate writes.
pub unsafe fn rebuild_animation_objects_807939e0(this: usize) {
    let pakkun = DaWmPakkun::at(this);
    abi_call2!(BMDL_REMOVE_ANM, pakkun.model_addr(), 0);
    vmethod1(this + 0x70C, 0x18, (this + 0x784) as u32);
    call_f32_u32(FANM_SET_FRAME, platform::read_f32(crate::platform::rel(0x807D_001C)), (this + 0x784) as u32);
    call_f32_u32(BANM_SET_RATE, platform::read_f32(crate::platform::rel(0x807D_0014)), (this + 0x784) as u32);
    call_f32_u32(BANM_SET_RATE, platform::read_f32(crate::platform::rel(0x807D_001C)), (this + 0x7F4) as u32);
}

/// Copies the finished `+0x784` animation into the `+0x74C` follow-up slot.
///
/// # Original
/// - Ghidra: `FUN_80793a60` at `0x80793A60` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80793a60_FUN_80793a60.c`
///
/// # Arguments
/// * `this` - live actor with the `+0x70C`, `+0x74C` and `+0x784` holders.
///
/// # Returns
/// `true` when `0x80169020` reports the `+0x784` animation as finished.
///
/// # Side effects
/// On finish, builds one clip from `0x8023A0B0`, compiles it into `+0x74C`,
/// applies the shared rates and calls the actor's virtual slot `+0xF0`.
///
/// # Safety
/// The three animation holders and the `+0x60` vtable must be live.
///
/// # Confidence
/// medium - every call and store is literal; the `0x8023A0B0` clip source at
/// `+0x864` is inferred from the neighbouring loader bodies.
pub unsafe fn start_follow_animation_when_finished_80793a60(this: usize) -> bool {
    let pakkun = DaWmPakkun::at(this);
    let finished = abi_call1!(FANM_IS_STOP, this + 0x784);
    if finished != 0 {
        let mut clip = crate::platform::GuestLocal::new( [abi_call2!(
            RES_FILE_GET_RES_ANM_CHR,
            this + 0x864,
            platform::read_u32(crate::platform::rel(0x8081_B2EC))
        )]);
        abi_call4!(
            ANM_CHR_SET_ANM,
            this + 0x74C,
            pakkun.model_addr(),
            clip.as_mut_ptr() as u32,
            0
        );
        call_f32_u32x2(
            MDL_SET_ANM,
            platform::read_f32(crate::platform::rel(0x807D_0024)),
            pakkun.model_addr(),
            (this + 0x74C) as u32
        );
        call_f32_u32(BANM_SET_RATE, platform::read_f32(crate::platform::rel(0x807D_0014)), (this + 0x74C) as u32);
        call_f32_u32(FANM_SET_FRAME, platform::read_f32(crate::platform::rel(0x807D_001C)), (this + 0x74C) as u32);
        actor_method0(this, 0xF0);
    }
    finished != 0
}

/// Walks the `0x291` actor chain until one carries the requested low nibble.
///
/// # Original
/// - Ghidra: `FUN_80793bc0` at `0x80793BC0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80793bc0_FUN_80793bc0.c`
///
/// # Arguments
/// * `kind` - low-nibble value to match against `*(node + 4) & 0xF`.
///
/// # Returns
/// Nothing; the matching node is left in `r3` on the shipped ABI.
///
/// # Side effects
/// None beyond the two `0x80162D50` chain queries.
///
/// # Safety
/// The `0x291` chain, if any, must be a live actor list.
///
/// # Confidence
/// high - the zero test, the `rlwinm r0,r0,0,28,31` mask and the two calls are
/// the whole body.
pub unsafe fn find_chain_actor_by_kind_80793bc0(kind: u32) -> u32 {
    let mut node = abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x291u32, 0u32) as usize;
    while node != 0 && kind != (Rec80793bc0Node::at(node).unk_4() & 0xF) {
        node = abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x291u32, node) as usize;
    }
    node as u32
}
