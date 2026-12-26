//! `daWmDancePakkun_c`: the dancing Piranha Plant on the world map (`pakkun`
//! model), 9 functions.
//!
//! Start at [`da_wm_dance_pakkun_create_model`] (it loads the model and its two parts). The fields
//! are typed by the [`DaWmDancePakkun`] view of guest memory
//! (`layouts/worldmap/daWmDancePakkun_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use super::engine::*;
use crate::game::layouts::{DBaseActor, DWmDemoActor, DaWmDancePakkun, FBase};

/// Data table at `0x8081_51D4`, indexed by `da_wm_dance_pakkun_calc_model_80762010`.
const TBL_808151D4: usize = 0x8081_51D4;

/// `"pakkun"`
const STR_PAKKUN: usize = 0x8081_5240;
/// `"g3d/pakkun.brres"`
const STR_G3D_PAKKUN_BRRES: usize = 0x8081_522C;


// ---------------------------------------------------------------------------
// Wave 114, group 2: the `pakkun` course actor (0x80761A60..0x80762B30)
//
// A piranha-plant prop that loads `g3d/pakkun.brres` into two part adapters
// (`+0x1AC` size `0x224` and `+0x1EC` size `0x20`) and drives them from three
// `0x38`-byte animation records at `+0x22C`. The constructor is
// [`da_wm_dance_pakkun_ctor`], the loader [`da_wm_dance_pakkun_create_model`], and the per-frame body
// [`dispatch_state_interface_80762890`]. The class name is inferred from the model string; the
// layout is literal.
// ---------------------------------------------------------------------------

/// Constructs the `pakkun` course actor.
///
/// # Original
/// - Ghidra: `FUN_80761A60` at `0x80761A60` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80761a60_FUN_80761a60.c`
///
/// # Arguments
/// - `plant`: storage for the actor; the caller allocates it.
///
/// # Returns
/// `plant`.
///
/// # Side effects
/// Runs the base constructor, installs the class vtable `0x80815248` at
/// `+0x60`, initialises the holder `+0x18C`, clears `+0x1A8`, constructs the two
/// part adapters `+0x1AC`/`+0x1EC`, the `0x38`-byte animation array `+0x22C`,
/// and the two NW4R transform nodes `+0x270`/`+0x298` with the shared vtable
/// word `0x803295D8` then the REL vtable `0x807FEF40`/`0x80329578`.
///
/// # Safety
/// `plant` must point to at least `0x2B8` writable bytes.
///
/// # Confidence
/// high - every vtable word, call and offset is literal.
pub unsafe fn da_wm_dance_pakkun_ctor(plant: usize) -> usize {
    let dance_pakkun = DaWmDancePakkun::at(plant);
    abi_call1!(D_WM_DEMO_ACTOR_CT, plant);
    dance_pakkun.set_unk_184(0xFFFF_FFFF);
    platform::write_u32(plant + DaWmDancePakkun::OFFSET_VPTR, crate::platform::rel(0x8081_5248));
    abi_call1!(D_HEAP_ALLOCATOR_CT, plant + 0x18C);
    dance_pakkun.set_unk_1a8(0);
    abi_call1!(MDL_CT, plant + 0x1AC);
    abi_call1!(MDL_CT, plant + 0x1EC);
    // unknown: 0x802DC9A0 builds the inline array at +0x22C: one 0x38-byte
    // element constructed by 0x806F0060 and destroyed by 0x8064B270.
    abi_call5!(
        CONSTRUCT_ARRAY,
        plant + 0x22C,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        1
    );
    dance_pakkun.set_unk_268(0);
    dance_pakkun.set_unk_264(0x8032_95D8);
    dance_pakkun.set_unk_26c(0);
    abi_call1!(M_ALLOCATOR_CT, plant + 0x270);
    dance_pakkun.set_unk_28c(0x8032_95D8);
    dance_pakkun.set_unk_264(crate::platform::rel(0x807F_EF40));
    dance_pakkun.set_unk_290(0);
    dance_pakkun.set_unk_294(0);
    abi_call1!(M_ALLOCATOR_CT, plant + 0x298);
    dance_pakkun.set_unk_2b4(0);
    dance_pakkun.set_unk_28c(0x8032_9578);
    plant
}


/// Destroys the `pakkun` course actor.
///
/// # Original
/// - Ghidra: `FUN_80761B40` at `0x80761B40` (216 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80761b40_FUN_80761b40.c`
///
/// # Arguments
/// - `plant`: the actor.
/// - `free`: when positive, the storage is released after teardown.
///
/// # Returns
/// `plant`.
///
/// # Side effects
/// Releases the two transform nodes, the animation array (`0x802DCA98`), both
/// part adapters, the holder, three base sub-objects (`0x8016A340`,
/// `0x8016A780`, `0x800F2770`) and, when `free > 0`, the allocation.
///
/// # Safety
/// `plant` must be a live actor; `free > 0` requires heap storage.
///
/// # Confidence
/// high - the order of the seven releases and the final free are literal.
pub unsafe fn da_wm_dance_pakkun_dtor(plant: usize, free: i32) -> usize {
    let demo = DWmDemoActor::at(plant);
    abi_call2!(ANM_TEX_SRT_DT, plant + 0x28C, 0xFFFF_FFFF);
    // observed: the export's `plant + 0x264 != 0` test is always true; the
    // sub-object at +0x264 is released unconditionally.
    abi_call2!(BANM_DT, plant + 0x264, 0);
    abi_call4!(0x802D_CA98, plant + 0x22C, crate::platform::rel(0x8064_B270u32), 0x38, 1);
    abi_call2!(MDL_DT, plant + 0x1EC, 0xFFFF_FFFF);
    abi_call2!(MDL_DT, plant + 0x1AC, 0xFFFF_FFFF);
    abi_call2!(D_HEAP_ALLOCATOR_DT, plant + 0x18C, 0xFFFF_FFFF);
    abi_call2!(SMDL_DT, demo.model_smdl_addr(), 0xFFFF_FFFF);
    abi_call2!(M_HEAP_ALLOCATOR_DT, demo.heap_view_addr(), 0xFFFF_FFFF);
    abi_call2!(D_WM_ACTOR_DT, plant, 0);
    if free > 0 {
        abi_call1!(F_BASE_DL, plant);
    }
    plant
}

/// Releases the `pakkun` actor's linked object at `+0x2DC`.
///
/// # Original
/// - Ghidra: `FUN_80761E60` at `0x80761E60` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80761e60_FUN_80761e60.c`
///
/// # Arguments
/// - `plant`: the actor; owned object pointer at `+0x2DC`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Calls vtable slot `+8` with flag `1` on the owned object, if any.
///
/// # Safety
/// The pointer at `+0x2DC` must be null or a live object.
///
/// # Confidence
/// high - the null test and the virtual call are literal.
pub unsafe fn release_linked_object_80761e60(plant: usize) -> u32 {
    let dance_pakkun = DaWmDancePakkun::at(plant);
    let object = dance_pakkun.unk_2dc() as usize;
    if object != 0 {
        vmethod1(object, 8, 1);
    }
    1
}

/// Loads `g3d/pakkun.brres` into the actor's two part adapters.
///
/// # Original
/// - Ghidra: `FUN_80761EB0` at `0x80761EB0` (324 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80761eb0_FUN_80761eb0.c`
///
/// # Arguments
/// - `plant`: the actor; the receiver is hidden behind `0x802DCD74`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Mounts the `pakkun` archive member (`0x800DF180`, strings at `0x8081522C`
/// and `0x80815240`), attaches the model to `+0x1A8`, builds the two adapters
/// `+0x1AC` (`0x224` bytes) and `+0x1EC` (`0x20` bytes) through `0x80169D90`,
/// the clip player `+0x22C` through `0x801650D0` with the `cs_wait` clip
/// (`0x80815228`), sets the byte `+0x260` and both clip rates.
///
/// # Safety
/// `plant` must be live and writable; the archive must be mounted.
///
/// # Confidence
/// medium - calls, sizes and strings are literal, but the receiver is recovered
/// from the compiler helper and the two `0x80169D90` calls share one model
/// pointer.
pub unsafe fn da_wm_dance_pakkun_create_model(plant: usize) {
    let dance_pakkun = DaWmDancePakkun::at(plant);
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        plant + 0x18C,
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20
    );

    let holder = abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(STR_PAKKUN),
        crate::platform::rel(STR_G3D_PAKKUN_BRRES)
    );
    dance_pakkun.set_unk_1a8(holder);

    let mut model = crate::platform::GuestLocal::new( [abi_call2!(RES_FILE_GET_RES_MDL, plant + 0x1A8, crate::platform::rel(STR_PAKKUN))]);
    abi_call6!(
        MDL_CREATE,
        plant + 0x1AC,
        model.as_mut_ptr() as u32,
        plant + 0x18C,
        0x224,
        1,
        0
    );
    let mut model_copy = crate::platform::GuestLocal::new( [model[0]]);
    abi_call6!(
        MDL_CREATE,
        plant + 0x1EC,
        model_copy.as_mut_ptr() as u32,
        plant + 0x18C,
        0x20,
        1,
        0
    );

    let mut clip = crate::platform::GuestLocal::new( [abi_call2!(
        RES_FILE_GET_RES_ANM_CHR,
        plant + 0x1A8,
        platform::read_u32(crate::platform::rel(0x8081_5228))
    )]);
    let mut model_for_clip = crate::platform::GuestLocal::new( [model[0]]);
    abi_call5!(
        ANM_CHR_CREATE,
        plant + 0x22C,
        model_for_clip.as_mut_ptr() as u32,
        clip.as_mut_ptr() as u32,
        plant + 0x18C,
        0
    );

    dance_pakkun.set_unk_260(platform::read_u32(crate::platform::rel(0x807C_EE04)) as u8);
    call_f32_u32(
        BANM_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807C_EDF4)),
        (plant + 0x22C) as u32,
    );
    call_f32_u32(
        FANM_SET_FRAME,
        platform::read_f32(crate::platform::rel(0x807C_EDF4)),
        (plant + 0x22C) as u32,
    );
    vmethod1(plant + 0x1AC, 0x18, (plant + 0x22C) as u32);
    abi_call1!(0x800F_2A30, plant + 0x1AC);
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, plant + 0x18C);
}

/// Ticks the `pakkun` actor's first part adapter.
///
/// # Original
/// - Ghidra: `FUN_80762000` at `0x80762000` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80762000_FUN_80762000.c`
///
/// # Arguments
/// - `plant`: the actor; part at `+0x1AC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls vtable slot `+0x1C` of the part (the NW4R "calc" hook).
///
/// # Safety
/// `plant + 0x1AC` must hold a live part.
///
/// # Confidence
/// medium - the export warns about an unrecovered jump table, but the emitted
/// body is a single virtual call whose slot and receiver are explicit.
pub unsafe fn call_member_1ac_slot_1c_80762000(plant: usize) {
    vmethod0(plant + 0x1AC, 0x1C);
}

/// Applies the actor's per-variant offset, heading and tint.
///
/// # Original
/// - Ghidra: `FUN_807621B0` at `0x807621B0` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807621b0_FUN_807621b0.c`
///
/// # Arguments
/// - `plant`: the actor; position `+0xAC..+0xB4`, heading `+0x102`, colour
///   `+0xDC..+0xE4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds the offsets at `0x80815210`/`0x80815214`/`0x80815218` to the position,
/// pins the heading to `0x4000`, runs the empty stub `0x807622A0`, writes the
/// tint at `0x808151D0` to all three colour channels and then
/// [`set_unk_2bc_80762240`].
///
/// # Safety
/// `plant` must be live.
///
/// # Confidence
/// high - the three additions, the heading store and the colour triple are
/// literal.
pub unsafe fn apply_dance_pakkun_spawn_transform_807621b0(plant: usize) {
    let body = DBaseActor::at(plant);
    body.pos().set_x(body.pos().x() + platform::read_f32(crate::platform::rel(0x8081_5210)));
    body.pos().set_y(body.pos().y() + platform::read_f32(crate::platform::rel(0x8081_5214)));
    let z = body.pos().z() + platform::read_f32(crate::platform::rel(0x8081_5218));
    body.angle().set_y(0x4000);
    body.pos().set_z(z);

    // observed: 0x807622A0 has an empty body in the export.
    platform::call0(crate::platform::rel(0x8076_22A0));

    let tint = platform::read_u32(crate::platform::rel(0x8081_51D0));
    body.scale().set_x(f32::from_bits(tint));
    body.scale().set_y(f32::from_bits(tint));
    body.scale().set_z(f32::from_bits(tint));
    set_unk_2bc_80762240(plant);
}

/// Clears the actor's counter at `+0x2BC`.
///
/// # Original
/// - Ghidra: `FUN_80762240` at `0x80762240` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80762240_FUN_80762240.c`
///
/// # Arguments
/// - `plant`: the actor; counter word at `+0x2BC` (decimal `700`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes zero to `+0x2BC`.
///
/// # Safety
/// `plant + 0x2BC` must be writable.
///
/// # Confidence
/// high - one store, literal offset.
pub unsafe fn set_unk_2bc_80762240(plant: usize) {
    let dance_pakkun = DaWmDancePakkun::at(plant);
    dance_pakkun.set_unk_2bc(0);
}

/// Empty 4-byte body (`blr`).
///
/// # Original
/// - Ghidra: `FUN_807622a0` at `0x807622A0` (4 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807622a0_FUN_807622a0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None. The whole body is the `blr`.
///
/// # Safety
/// No requirements.
///
/// # Confidence
/// high - the raw word is `4E800020`.
pub unsafe fn da_wm_dance_pakkun_calc_model() {}

/// Drives the pose slider, recomputes one source angle and re-applies the
/// actor transform to a part.
///
/// The normalised slider `0x80168080(+0x22C) / (+0x254 - 1.0)` is scaled by the
/// per-variant entry at `0x808151D4 + (word[+0x4] & 0xFF) * 8` and added to the
/// Y position. The same ratio is recomputed; when `0x801680C0(+0x22C)` is not
/// positive it becomes `2.0 - ratio`, and `180.0 * ratio * 0x8042DCDC` is
/// truncated to a halfword that replaces the second source angle `+0x102`.
/// Finally it builds the matrix at `+0x7C` from the position, applies the three
/// angle vectors through `0x8016EF50`, and hands the matrix and colour words to
/// the part.
///
/// # Original
/// - Ghidra: `FUN_80762010` at `0x8076_2010` (404 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80762010_FUN_80762010.c`
///
/// # Arguments
/// * `this` - actor; position `+0xAC..+0xB4`, source angles `+0x100..+0x104`,
///   variant word `+0x4`, clip `+0x22C`, length `+0x254`, colour block `+0xDC`.
/// * `part` - model part receiving the built matrix and colour.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the Y position local and the second angle vector, then calls
/// `0x801C0BD0`, `0x8016EF50`, `0x8016A170`, `0x8016A150` and `0x8016A1A0`.
///
/// # Safety
/// `this` must be a live object of this family and `part` a live model part.
///
/// # Confidence
/// medium - every constant is read from the REL (`0x807CEE08 = 1.0`,
/// `0x807CEE10` is the double `2.0`, `0x807CEE18 = 180.0`,
/// `0x807CEDF4 = 0.0`, `0x808151D4` is the scale table), and the
/// `ldexpf`/`GQR0` guards in the export are compiler noise for plain `lfs`.
/// Only the roles of `0x80168080`/`0x801680C0` (clip frame and clip progress)
/// are inferred from their other call sites; `0x8042DCDC` is a main.dol float
/// that cannot be read from the REL and is therefore loaded at run time.
pub unsafe fn da_wm_dance_pakkun_calc_model_80762010(this: usize, part: usize) {
    let dance_pakkun = DaWmDancePakkun::at(this);
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    let variant = (fbase.params() & 0xFF) as usize;
    let angle_x = body.angle().x() as u16;
    let angle_z = body.angle().z() as u16;

    let ratio = call_f32_1(BANM_GET_FRAME, (this + 0x22C) as u32)
        / (dance_pakkun.unk_254() - platform::read_f32(crate::platform::rel(0x807C_EE08)));
    let y = body.pos().y()
        + ratio * platform::read_f32(crate::platform::rel(TBL_808151D4) + variant * 8);

    let ratio = call_f32_1(BANM_GET_FRAME, (this + 0x22C) as u32)
        / (dance_pakkun.unk_254() - platform::read_f32(crate::platform::rel(0x807C_EE08)));
    let ratio = if call_f32_1(BANM_GET_RATE, (this + 0x22C) as u32)
        <= platform::read_f32(crate::platform::rel(0x807C_EDF4))
    {
        // observed: 0x807CEE10 holds the double 2.0; the subtraction is
        // computed in f64 and rounded back to f32 by the following `fmuls`.
        2.0f32 - ratio
    } else {
        ratio
    };
    let angle_y = (platform::read_f32(crate::platform::rel(0x807C_EE18))
        * ratio
        * platform::read_f32(0x8042_DCDC)) as i32 as u16;

    call_f32x3_u32(
        PSMTX_TRANS,
        body.pos().x(),
        y,
        body.pos().z(),
        body.matrix_addr(),
    );

    // observed: each stack slot is a two-halfword vector; only element 0 is set.
    let mut x = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut y_angle = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut z = crate::platform::GuestLocal::new( [0u16; 2]);
    x[0] = angle_x;
    y_angle[0] = angle_y;
    z[0] = angle_z;
    abi_call4!(
        M_MTX_ZX_YROT_M,
        body.matrix_addr(),
        x.as_mut_ptr() as u32,
        y_angle.as_mut_ptr() as u32,
        z.as_mut_ptr() as u32
    );

    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, part, body.matrix_addr());
    abi_call2!(SCN_LEAF_SET_SCALE, part, body.scale().addr);
    abi_call2!(SCN_LEAF_CALC, part, 0);
}
