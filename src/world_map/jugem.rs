//! `daWmJugem_c`: the Lakitu cloud actor (`jugem` and `cloud` models), 5
//! functions.
//!
//! Start at [`da_wm_jugem_create_model`] (it loads the models). The fields are typed by the
//! [`DaWmJugem`] view of guest memory (`layouts/worldmap/daWmJugem_c.json`);
//! engine calls are named in [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DaWmJugem, FBase, RecDaWmJugemCtorObject};
use super::engine::*;

/// `"jugem"`
const STR_JUGEM: usize = 0x8081_AD70;
/// `"g3d/jugem.brres"`
const STR_G3D_JUGEM_BRRES: usize = 0x8081_AD60;
/// `"cloud"`
const STR_CLOUD: usize = 0x8081_AD78;
/// `"character_SV"`
const STR_CHARACTER_SV: usize = 0x8081_AD80;
/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_AD90;


/// Builds the cloud-platform actor's animation rig in caller-provided storage.
///
/// Installs the `character_SV` base vtable `0x8031BF68` at `+0x60`, initialises
/// the `+0x184` sub-object, replaces the vtable with the class table
/// `0x8081ADB0`, initialises the `+0x6E8` animation holder, builds the two
/// 0x38-byte single-element arrays at `+0x704`/`+0x7BC` and the two pane
/// holders at `+0x73C`/`+0x77C`, and copies the word `0x807CFE38` to `+0x7FC`.
///
/// # Original
/// - Ghidra: `FUN_80790470` at `0x80790470` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80790470_FUN_80790470.c`
///
/// # Arguments
/// * `object` - pre-allocated actor object.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Writes the vtable/field layout and runs five embedded constructors.
///
/// # Safety
/// `object` must point to writable storage of this class and every called
/// constructor must be initialised.
///
/// # Confidence
/// medium - every store and call is literal; the base constructor `0x800F5FD0`
/// is printed without its `this` argument, which is re-supplied from the call
/// site, and the role of `+0x7FC` is unknown.
pub unsafe fn da_wm_jugem_ctor(object: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x800F5FD0.
    abi_call1!(D_WM_DEMO_ACTOR_CT, object);
    RecDaWmJugemCtorObject::at(object).set_unk_60(0x8031_BF68);
    // unknown: 0x800F6F40 initialises the +0x184 sub-object.
    abi_call1!(0x800F_6F40, object + 0x184);
    RecDaWmJugemCtorObject::at(object).set_unk_60(crate::platform::rel(0x8081_ADB0));
    // unknown: 0x80069020 initialises the +0x6E8 animation holder.
    abi_call1!(D_HEAP_ALLOCATOR_CT, object + 0x6E8);
    // unknown: 0x802DC9A0 builds one 0x38-byte element at +0x704.
    abi_call5!(CONSTRUCT_ARRAY, object + 0x704, crate::platform::rel(0x806F_0060u32), crate::platform::rel(0x8064_B270u32), 0x38, 1);
    // unknown: 0x80169CD0 initialises the +0x73C pane holder.
    abi_call1!(MDL_CT, object + 0x73C);
    // unknown: 0x80169CD0 initialises the +0x77C pane holder.
    abi_call1!(MDL_CT, object + 0x77C);
    abi_call5!(CONSTRUCT_ARRAY, object + 0x7BC, crate::platform::rel(0x806F_0060u32), crate::platform::rel(0x8064_B270u32), 0x38, 1);
    // unknown: 0x807CFE38 is copied verbatim; float or handle not provable.
    RecDaWmJugemCtorObject::at(object).set_unk_7fc(platform::read_u32(crate::platform::rel(0x807C_FE38)));
    object
}


/// Releases the actor's four animation holders when the owner marker changes.
///
/// `0x8016A5D0` yields the current scene marker; when it differs from the word
/// cached at `+0x6FC`, the virtual `+0x10` slot of the two 0x38-byte arrays
/// (`+0x704`, `+0x7BC`) and of the two pane holders (`+0x73C`, `+0x77C`) is
/// called so they detach from the old scene.
///
/// # Original
/// - Ghidra: `FUN_807907b0` at `0x807907B0` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807907b0_FUN_807907b0.c`
///
/// # Arguments
/// * `this` - live actor of this class.
///
/// # Returns
/// Always 1.
///
/// # Side effects
/// Four virtual calls in slot `+0x10`; no field is updated.
///
/// # Safety
/// `this` must be live, the four objects must still be constructed and
/// `0x8016A5D0` must be callable.
///
/// # Confidence
/// medium - the guard, the four receivers and the slot are literal; the value
/// returned by `0x8016A5D0` and the meaning of `+0x6FC` are inferred.
pub unsafe fn release_animation_holders_on_owner_change_807907b0(this: usize) -> u32 {
    let jugem = DaWmJugem::at(this);
    let marker = call0_ret(0x8016_A5D0);
    if jugem.unk_6fc() != marker {
        vmethod0(this + 0x704, 0x10);
        vmethod0(this + 0x73C, 0x10);
        vmethod0(this + 0x7BC, 0x10);
        vmethod0(this + 0x77C, 0x10);
    }
    1
}

/// Loads the `jugem`/`cloud` panes and the `character_SV` model.
///
/// Opens the `+0x6E8` render block, loads `g3d/jugem.brres` through
/// `0x800DF180`, binds the `jugem` pane into `+0x73C` and the `cloud` pane into
/// `+0x77C`, builds the `cs_wait` and `cloud_wait` animations at `+0x704` and
/// `+0x7BC`, and finishes with the `character_SV` / `g3d/model.brres` model.
///
/// # Original
/// - Ghidra: `FUN_80790840` at `0x80790840` (444 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80790840_FUN_80790840.c`
///
/// # Arguments
/// * `this` - live actor; Ghidra prints no parameters and recovers the object
///   through the `0x802DCD64` register-save thunk.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates the archive and four NW4R sub-objects, writes `+0x6E8`, `+0x704`,
/// `+0x738`, `+0x73C`, `+0x77C`, `+0x7BC`, `+0x7F0` and the model at `+0x00`.
///
/// # Safety
/// `this` must be a constructed actor, the resource manager at `G_RES_MNG`
/// must be up and the two string-table entries must be readable.
///
/// # Confidence
/// medium - the strides, both pane names and the animation names are literal;
/// the callees are unnamed NW4R helpers whose argument order follows the other
/// loaders in this file.
pub unsafe fn da_wm_jugem_create_model(this: usize) {
    let jugem = DaWmJugem::at(this);
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        this + 0x6E8,
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20
    );
    let mut archive = crate::platform::GuestLocal::new( [abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(STR_JUGEM),
        crate::platform::rel(STR_G3D_JUGEM_BRRES)
    )]);
    let mut model = crate::platform::GuestLocal::new( abi_call2!(RES_FILE_GET_RES_MDL, archive.as_mut_ptr() as u32, crate::platform::rel(STR_JUGEM)));
    abi_call6!(
        MDL_CREATE,
        this + 0x73C,
        (model.as_mut_ptr() as *mut u32) as u32,
        this + 0x6E8,
        0x20,
        1,
        0
    );
    let mut cloud = crate::platform::GuestLocal::new( abi_call2!(RES_FILE_GET_RES_MDL, archive.as_mut_ptr() as u32, crate::platform::rel(STR_CLOUD)));
    abi_call6!(
        MDL_CREATE,
        this + 0x77C,
        (cloud.as_mut_ptr() as *mut u32) as u32,
        this + 0x6E8,
        0x20,
        1,
        0
    );
    let mut wait = crate::platform::GuestLocal::new( abi_call2!(
        RES_FILE_GET_RES_ANM_CHR,
        archive.as_mut_ptr() as u32,
        platform::read_u32(crate::platform::rel(0x8081_AD48))
    ));
    let mut pair = crate::platform::GuestLocal::new( [*model, *wait]);
    abi_call5!(
        ANM_CHR_CREATE,
        this + 0x704,
        (pair.as_mut_ptr().add(0) as *mut u32) as u32,
        (wait.as_mut_ptr() as *mut u32) as u32,
        this + 0x6E8,
        0
    );
    jugem.set_unk_738(0);
    call_f32_u32(
        BANM_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807C_FE40)),
        (this + 0x704) as u32,
    );
    let mut cloud_wait = crate::platform::GuestLocal::new( abi_call2!(
        RES_FILE_GET_RES_ANM_CHR,
        archive.as_mut_ptr() as u32,
        platform::read_u32(crate::platform::rel(0x8081_AD58))
    ));
    let mut cloud_pair = crate::platform::GuestLocal::new( [*cloud, *cloud_wait]);
    abi_call5!(
        ANM_CHR_CREATE,
        this + 0x7BC,
        (cloud_pair.as_mut_ptr().add(0) as *mut u32) as u32,
        (cloud_wait.as_mut_ptr() as *mut u32) as u32,
        this + 0x6E8,
        0
    );
    jugem.set_unk_7f0(0);
    call_f32_u32(
        BANM_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807C_FE40)),
        (this + 0x7BC) as u32,
    );
    vmethod1(this + 0x73C, 0x18, (this + 0x704) as u32);
    vmethod1(this + 0x77C, 0x18, (this + 0x7BC) as u32);
    abi_call1!(0x800F_2A30, this + 0x73C);
    abi_call1!(0x800F_2A30, this + 0x77C);
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, this + 0x6E8);
    abi_call5!(
        0x800F_6710,
        this,
        crate::platform::rel(STR_CHARACTER_SV),
        crate::platform::rel(STR_G3D_MODEL_BRRES),
        crate::platform::rel(STR_CHARACTER_SV),
        1
    );
}

/// Binds the class-0 animation table and advances the actor's animation.
///
/// When the low nibble of the type word at `+0x04` is zero, the class table
/// `0x8031BEFC` is bound with the loop flag set, and the animation is stepped.
///
/// # Original
/// - Ghidra: `FUN_80790be0` at `0x80790BE0` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80790be0_FUN_80790be0.c`
///
/// # Arguments
/// * `this` - actor whose `+0x04` word selects the model table.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May bind an animation table, then steps the animation frame.
///
/// # Safety
/// `this` must be a live actor with the animation fields.
///
/// # Confidence
/// high - the nibble mask, the table address and both calls are literal.
pub unsafe fn bind_class0_animation_table_80790be0(this: usize) {
    let fbase = FBase::at(this);
    if fbase.params() & 0xF == 0 {
        // unknown: 0x800F7560 binds the animation table 0x8031BEFC.
        abi_call4!(0x800F_7560, this, 0x8031_BEFC, 0xFFFF_FFFF, 1);
    }
    // unknown: 0x800F78E0 advances the bound animation.
    abi_call1!(D_WM_ENEMY_INIT_EXEC, this);
}

/// Resets the two animation counters to state 1.
///
/// # Original
/// - Ghidra: `FUN_80790cb0` at `0x80790CB0` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80790cb0_FUN_80790cb0.c`
///
/// # Arguments
/// * `this` - live actor of this class.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `1` to `+0x6C8` and `+0x6CC`, plus one unnamed helper call.
///
/// # Safety
/// `this` must be a live actor with those fields.
///
/// # Confidence
/// medium - both stores are literal; `0x800F84C0` is printed with no
/// arguments, so its role (animation reset) is inferred.
pub unsafe fn d_mode_select_initialize_state_exit_anime_end_wait(this: usize) {
    let jugem = DaWmJugem::at(this);
    platform::call1(0x800F_84C0, this as u32);
    jugem.set_unk_6c8(1);
    jugem.set_unk_6cc(1);
}
