//! `daWmCsW3Palm_c`: the palm tree of the world 3 cutscene (`CS_W3_PALM`
//! model), 4 functions.
//!
//! Start at [`da_wm_cs_w3_palm_ctor`] (the constructor). The fields are typed by the
//! [`DaWmCsW3Palm`] view of guest memory
//! (`layouts/worldmap/daWmCsW3Palm_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DBaseActor, DaWmCsW3Palm, Rec8078d7c0This, RecDaWmCsW3PalmCreateModelThis, WmCsW3PalmUnk1f4};
use super::engine::*;

/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_A3F8;
/// `"CS_W%d_Palm"`
const STR_CS_WN_PALM: usize = 0x8081_A408;
/// `daWmCsW3Palm_c`'s vtable.
const VTABLE: u32 = 0x8081_A418;


/// Constructs the actor that owns the `0x807E3E98` six-word sub-object.
///
/// # Original
/// - Ghidra: `FUN_8078d290` at `0x8078D290` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8078d290_FUN_8078d290.c`
///
/// # Arguments
/// * `actor` - writable actor storage; vtable slot `+0x60`, kill id `+0x184`,
///   model instance `+0x18C`, byte `+0x1A8`, motion object `+0x1AC`,
///   animation sub-object `+0x1B8`.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Runs the shared base constructor `0x800F5FD0`, installs vtable
/// `0x8081A418`, builds the model at `+0x18C` (`0x80069020`), zeroes `+0x1A8`,
/// builds the motion block at `+0x1AC` (`0x8016A2F0`) and the six-word animation
/// block at `+0x1B8` (`0x80168D10`), then overwrites its first word with
/// `0x807E3E98`.
///
/// # Safety
/// `actor` must provide the full object size and be aligned.
///
/// # Confidence
/// high - every offset, vtable and call target is literal; the base
/// constructor's lost `this` is restored the same way as the other 52 call
/// sites in this export (`da_wm_anchor_ctor`).
pub unsafe fn da_wm_cs_w3_palm_ctor(actor: usize) -> usize {
    let cs_w3_palm = DaWmCsW3Palm::at(actor);
    abi_call1!(D_WM_DEMO_ACTOR_CT, actor);
    cs_w3_palm.set_unk_184(0xFFFF_FFFF);
    platform::write_u32(actor + DaWmCsW3Palm::OFFSET_VPTR, crate::platform::rel(VTABLE));
    abi_call1!(D_HEAP_ALLOCATOR_CT, cs_w3_palm.heap_allocator_addr());
    cs_w3_palm.set_unk_1a8(0);
    abi_call1!(SMDL_CT, cs_w3_palm.model_addr());
    abi_call1!(FANM_CT, cs_w3_palm.chr_anim_addr());
    platform::write_u32(cs_w3_palm.chr_anim_addr() as usize, crate::platform::rel(0x807E_3E98));
    actor
}


/// Builds the per-variant palm model and its clip pair.
///
/// Opens the render block at `+0x18C`, formats `"CS_W%d"`/`"CS_W%d_Palm"`
/// (`0x8081A3F0`/`0x8081A408`) with `byte[0x8042A24D] + 1`, mounts
/// `g3d/model.brres` (`0x8081A3F8`) from that name and binds the result at
/// `+0x1AC`. For variant `1` the base model is mounted first and the `_Palm`
/// name is then used for the clip; every other variant mounts `_Palm`
/// directly. The clip is attached at `+0x1B8` with `1.0`/`0.0` timings.
///
/// # Original
/// - Ghidra: `FUN_8078d560` at `0x8078_D560` (428 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078d560_FUN_8078d560.c`
///
/// # Arguments
/// * `this` - object with the model block at `+0x18C..+0x1EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x18C`, `+0x1AC`, `+0x1B8`, `+0x1EC`; reads
/// `G_RES_MNG`/`0x8042A24D`.
///
/// # Safety
/// `this` must be a live object of this family and the resource manager at
/// `G_RES_MNG` must be initialised.
///
/// # Confidence
/// high - the twin of [`da_wm_small_cloud_create_model`]; both variant orders, the three strings
/// and the two float constants (`1.0` at `0x807C_FD58`, `0.0` at
/// `0x807C_FD5C`) were read out of the REL and confirmed against the raw words.
pub unsafe fn da_wm_cs_w3_palm_create_model(this: usize) {
    let cs_w3_palm = DaWmCsW3Palm::at(this);
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        cs_w3_palm.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20
    );

    // observed: r1+0x18 is a 28-byte scratch name buffer reused by both
    // format calls, and r1+0x14 is the one-word archive holder.
    let mut name = crate::platform::GuestLocal::new( [0u8; 28]);
    let variant = platform::read_u8(0x8042_A24D);
    let mut archive = crate::platform::GuestLocal::new([0u32; 1]);
    let mut model = crate::platform::GuestLocal::new(0u32);
    if variant == 1 {
        abi_call3!(
            0x802E_17DC,
            name.as_mut_ptr() as u32,
            crate::platform::rel(0x8081_A3F0u32), // "CS_W%d"
            variant as u32 + 1
        );
        *archive = [abi_call3!(
            D_RES_GET_RES,
            platform::read_u32(G_RES_MNG) + 4,
            name.as_mut_ptr() as u32,
            crate::platform::rel(STR_G3D_MODEL_BRRES) // "g3d/model.brres"
        )];
        abi_call3!(
            0x802E_17DC,
            name.as_mut_ptr() as u32,
            crate::platform::rel(STR_CS_WN_PALM), // "CS_W%d_Palm"
            variant as u32 + 1
        );
        *model = abi_call2!(RES_FILE_GET_RES_MDL, archive.as_mut_ptr() as u32, name.as_mut_ptr() as u32);
    } else {
        abi_call3!(
            0x802E_17DC,
            name.as_mut_ptr() as u32,
            crate::platform::rel(STR_CS_WN_PALM), // "CS_W%d_Palm"
            variant as u32 + 1
        );
        *archive = [abi_call3!(
            D_RES_GET_RES,
            platform::read_u32(G_RES_MNG) + 4,
            name.as_mut_ptr() as u32,
            crate::platform::rel(STR_G3D_MODEL_BRRES) // "g3d/model.brres"
        )];
        *model = abi_call2!(RES_FILE_GET_RES_MDL, archive.as_mut_ptr() as u32, name.as_mut_ptr() as u32);
    }

    abi_call6!(
        SMDL_CREATE,
        cs_w3_palm.model_addr(),
        model.as_mut_ptr() as u32,
        cs_w3_palm.heap_allocator_addr(),
        0x20,
        1,
        0
    );
    abi_call1!(0x800F_2A10, cs_w3_palm.model_addr());

    let mut clip = abi_call2!(
        RES_FILE_GET_RES_ANM_CHR,
        archive.as_mut_ptr() as u32,
        name.as_mut_ptr() as u32
    );
    // observed: r1+0x10 holds the model and r1+0x0C the clip, one two-word pair.
    let mut pair = crate::platform::GuestLocal::new( [clip, *model]);
    abi_call5!(
        ANM_CHR_CREATE,
        cs_w3_palm.chr_anim_addr(),
        (pair.as_mut_ptr().add(1) as *mut u32) as u32,
        (pair.as_mut_ptr().add(0) as *mut u32) as u32,
        cs_w3_palm.heap_allocator_addr(),
        0
    );
    RecDaWmCsW3PalmCreateModelThis::at(this).set_unk_1ec(0);
    call_f32_u32(
        BANM_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807C_FD58)),
        cs_w3_palm.chr_anim_addr(),
    );
    call_f32_u32(
        FANM_SET_FRAME,
        platform::read_f32(crate::platform::rel(0x807C_FD5C)),
        cs_w3_palm.chr_anim_addr(),
    );
    vmethod1(this + 0x1AC, 0x18, cs_w3_palm.chr_anim_addr());
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, cs_w3_palm.heap_allocator_addr());
}

/// Releases the `+0x1F4` node and its animation block when the node is active.
///
/// # Original
/// - Ghidra: `FUN_8078d7c0` at `0x8078D7C0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8078d7c0_FUN_8078d7c0.c`
///
/// # Arguments
/// * `this` - live actor; node pointer `+0x1F4`, value `+0x1E0`, animation
///   object `+0x1B8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// If `*(u8*)(*(node) + 0x0C)` is non-zero, calls `0x80102DB0(node, f1=+0x1E0)`
/// and then `0x801680E0(+0x1B8, f1)` with its result.
///
/// # Safety
/// `this` and the `+0x1F4` node must be live.
///
/// # Confidence
/// high - the flag byte, the `lfs` argument order (`r3` = node, `f1` = +0x1E0)
/// and both call targets are literal; the `(double)` cast is Ghidra's rendering
/// of the single-precision `lfs`, so [`call_f64_u32`] mirrors `set_model_anim_rate_807a10b0`.
pub unsafe fn sync_palm_animation_rate_8078d7c0(this: usize) {
    let cs_w3_palm = DaWmCsW3Palm::at(this);
    let node = cs_w3_palm.unk_1f4() as usize;
    let node_obj = WmCsW3PalmUnk1f4::at(node);
    if node_obj.unk_c() != 0 {
        // observed: the rate comes back in `f1` and stays there for the setter.
        let rate = call_f64_u32(
            D_WM_BGM_SYNC_GET_ANM_RATE,
            Rec8078d7c0This::at(this).unk_1e0() as f64,
            node as u32,
        );
        call_f32_u32(BANM_SET_RATE, rate as f32, cs_w3_palm.chr_anim_addr());
    }
}

/// Rebuilds the `+0x1AC` part matrix from the position and Euler angles.
///
/// # Original
/// - Ghidra: `FUN_8078d710` at `0x8078D710` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078d710_FUN_8078d710.c`
///
/// # Arguments
/// * `this` - object with position `+0xAC..+0xB4`, matrix `+0x7C`, angles
///   `+0x100..+0x104` and draw adapter `+0x1AC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Byte-identical to [`da_wm_start_calc_model`]: builds the matrix, sets the angles, copies
/// it into the `+0x1AC` adapter and enables it.
///
/// # Safety
/// `this` must be live and its `+0x1AC` adapter constructed.
///
/// # Confidence
/// high - the raw words are instruction-for-instruction identical to
/// [`da_wm_start_calc_model`]; only the relative `bl` displacements differ.
pub unsafe fn da_wm_cs_w3_palm_calc_model(this: usize) {
    let cs_w3_palm = DaWmCsW3Palm::at(this);
    let body = DBaseActor::at(this);
    let mut angle_x = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut angle_y = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut angle_z = crate::platform::GuestLocal::new( [0u16; 2]);
    angle_x[0] = body.angle().x() as u16;
    angle_y[0] = body.angle().y() as u16;
    angle_z[0] = body.angle().z() as u16;

    call_f32x3_u32(
        PSMTX_TRANS,
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
        body.matrix_addr(),
    );
    abi_call4!(
        M_MTX_ZX_YROT_M,
        body.matrix_addr(),
        angle_x.as_mut_ptr() as u32,
        angle_y.as_mut_ptr() as u32,
        angle_z.as_mut_ptr() as u32,
    );
    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, cs_w3_palm.model_addr(), body.matrix_addr());
    abi_call2!(SCN_LEAF_SET_SCALE, cs_w3_palm.model_addr(), body.scale().addr);
    abi_call2!(SCN_LEAF_CALC, cs_w3_palm.model_addr(), 0);
}
