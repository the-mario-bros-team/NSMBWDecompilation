//! `daWmManta_c`: the manta ray of the world map, 5 functions.
//!
//! Start at [`da_wm_manta_create_model`] (it loads the model resources). The fields are
//! typed by the [`DaWmManta`] view of guest memory
//! (`layouts/worldmap/daWmManta_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use super::engine::*;
use crate::game::layouts::{DBaseActor, DaWmManta};

/// `"togezo"`
const STR_TOGEZO: usize = 0x8081_6F98;
/// `"g3d/togezo.brres"`
const STR_G3D_TOGEZO_BRRES: usize = 0x8081_6F84;


/// Constructs the ship actor's resource holder and animation group.
///
/// # Original
/// - Ghidra: `FUN_80770fd0` at `0x80770fd0` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80770fd0_FUN_80770fd0.c`
///
/// # Arguments
/// * `this` - storage for the whole object.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Runs the base constructor `0x800F5FD0`, installs vtable `0x80816FA0` at
/// `+0x60`, builds the holder `+0x188` (`0x80069020`), clears `+0x1A4`,
/// builds the animation group `+0x1A8` (`0x80169CD0`) and the one-element
/// `0x38`-stride pool `+0x1E8` with constructor `0x806F0060` and destructor
/// `0x8064B270`.
///
/// # Safety
/// `this` must point to writable object storage and the NW4R/allocator helpers
/// must be initialised.
///
/// # Confidence
/// high - the vtable, the pool arguments and every call are literal.
pub unsafe fn da_wm_manta_ctor(this: usize) -> usize {
    let manta = DaWmManta::at(this);
    abi_call1!(D_WM_DEMO_ACTOR_CT, this);
    platform::write_u32(this + DaWmManta::OFFSET_VPTR, crate::platform::rel(0x8081_6FA0));
    abi_call1!(D_HEAP_ALLOCATOR_CT, manta.heap_allocator_addr());
    manta.set_unk_1a4(0);
    abi_call1!(MDL_CT, manta.model_addr());
    abi_call5!(
        CONSTRUCT_ARRAY,
        this + 0x1E8,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        1
    );
    this
}


// ---------------------------------------------------------------------------
// Wave 56: giant forest object and Peach-castle actors (0x807714F0..0x80777670)
//
// Two clusters from the `0x8077` bucket:
//  - an unnamed `0x5C7F4`-byte manager at `0x80771540` that owns three
//    fixed-stride inline arrays (stride `0xBF8`, `0x16518` and `0x3F08`) of
//    per-tree records, plus its array element constructors/destructors and the
//    three collision queries `0x80772180`/`0x80772280`/`0x80772300`;
//  - the `cobPeachCastle` course object and the `peach` actor that share the
//    `+0x1E4`/`+0x1E8` pane-record array and the `Fly_wmap_B1` /
//    `cobPeachCastleFlag` pane tables.
// ---------------------------------------------------------------------------

/// Returns the current world/area byte used by the ship and castle logic.
///
/// # Original
/// - Ghidra: `FUN_807714f0` at `0x807714f0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807714f0_FUN_807714f0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The byte at `0x8042A24D`. `// inferred:` it is the current world/area id:
/// `run_ship_takeoff_state_machine_807702a0` compares it against `2` before spawning effects.
///
/// # Side effects
/// None (one global byte read).
///
/// # Safety
/// Reads a fixed main.dol address; the module must be loaded.
///
/// # Confidence
/// medium - the load is literal, the meaning is inferred from its callers.
pub unsafe fn get_global_8042a24d_807714f0() -> u8 {
    platform::read_u8(0x8042_A24D)
}

/// Loads `g3d/togezo.brres` and binds its first animation into the group.
///
/// # Original
/// - Ghidra: `FUN_80771240` at `0x80771240` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80771240_FUN_80771240.c`
///
/// # Arguments
/// * `actor` - the ship actor; holder `+0x188`, resource `+0x1A4`, animation
///   group `+0x1A8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resets the holder (`0x800690C0`, `0x20`-byte record), loads the model with
/// `0x800DF180` from the mount `G_RES_MNG`, resolves the animation named
/// `togezo` (`0x80816F98`) in `g3d/togezo.brres` (`0x80816F84`) through
/// `0x80239E30`, binds it with `0x80169D90`, then starts and commits the
/// holder (`0x800F2A20`, `0x800690E0`).
///
/// # Safety
/// `actor` must be live and the mount at `G_RES_MNG` must be initialised.
///
/// # Confidence
/// high - both strings, the mount offset and every call argument are literal.
pub unsafe fn da_wm_manta_create_model(actor: usize) {
    let manta = DaWmManta::at(actor);
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        manta.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20
    );
    let resource = abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(STR_TOGEZO),
        crate::platform::rel(STR_G3D_TOGEZO_BRRES)
    );
    manta.set_unk_1a4(resource);

    let mut clip = crate::platform::GuestLocal::new( [0u32; 4]);
    clip[0] = abi_call2!(RES_FILE_GET_RES_MDL, actor + 0x1A4, crate::platform::rel(STR_TOGEZO));
    abi_call6!(
        MDL_CREATE,
        manta.model_addr(),
        clip.as_ptr() as u32,
        manta.heap_allocator_addr(),
        0x20,
        1,
        0
    );
    abi_call1!(0x800F_2A20, manta.model_addr());
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, manta.heap_allocator_addr());
}

/// Rebuilds the ship actor's matrix from its position and angle triple.
///
/// # Original
/// - Ghidra: `FUN_807712f0` at `0x807712f0` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807712f0_FUN_807712f0.c`
///
/// # Arguments
/// * `actor` - the ship actor; position `+0xAC..+0xB4`, angles `+0x100..+0x104`,
///   matrix `+0x7C` and scale `+0xDC`.
/// * `target` - the draw/interface object receiving the rebuilt transform.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the matrix with `0x801C0BD0`, writes the rotation triple with
/// `0x8016EF50`, and hands the matrix, the scale block and slot `0` to
/// `0x8016A170`/`0x8016A150`/`0x8016A1A0` on `target`.
///
/// # Safety
/// `actor` and `target` must be live and the matrix at `+0x7C` writable.
///
/// # Confidence
/// medium - the three float loads before `0x801C0BD0` are dead in the C export,
/// so the position triple is `// inferred:` from the existing
/// [`call_f32x3_u32`] prototype of that helper; everything else is literal.
pub unsafe fn da_wm_manta_calc_model(actor: usize, target: usize) {
    let body = DBaseActor::at(actor);
    let x = body.pos().x();
    let y = body.pos().y();
    let z = body.pos().z();
    let mut rotation = crate::platform::GuestLocal::new( [0i16; 3]);
    rotation[0] = body.angle().x();
    rotation[1] = body.angle().y();
    rotation[2] = body.angle().z();

    call_f32x3_u32(PSMTX_TRANS, x, y, z, body.matrix_addr());
    abi_call4!(
        M_MTX_ZX_YROT_M,
        body.matrix_addr(),
        rotation.as_ptr() as u32,
        rotation.as_ptr().add(1) as u32,
        rotation.as_ptr().add(2) as u32
    );
    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, target, body.matrix_addr());
    abi_call2!(SCN_LEAF_SET_SCALE, target, body.scale().addr);
    abi_call2!(SCN_LEAF_CALC, target, 0);
}

/// Resets the ship actor's scale triple and the `+0x224` word.
///
/// # Original
/// - Ghidra: `FUN_807713b0` at `0x807713b0` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807713b0_FUN_807713b0.c`
///
/// # Arguments
/// * `actor` - the ship actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x807CF370` to `+0xDC`, `+0xE0` and `+0xE4`, and clears `+0x224`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - two literal stores, one of them repeated three times.
pub unsafe fn reset_scale_and_clear_flag_807713b0(actor: usize) {
    let manta = DaWmManta::at(actor);
    let body = DBaseActor::at(actor);
    let scale = platform::read_u32(crate::platform::rel(0x807C_F370));
    body.scale().set_x(f32::from_bits(scale));
    body.scale().set_y(f32::from_bits(scale));
    body.scale().set_z(f32::from_bits(scale));
    manta.set_unk_224(0);
}
