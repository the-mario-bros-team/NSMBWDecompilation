//! `daWmKinokoBase_c`: the shared base of the Toad House actors (`cobKinoko`),
//! 6 functions.
//!
//! Start at [`da_wm_kinoko_base_create_model`] (it sets up the model and animation). The fields
//! are typed by the [`DaWmKinokoBase`] view of guest memory
//! (`layouts/worldmap/daWmKinokoBase_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::WmWordCell;
use crate::game::layouts::RecDaWmKinokoBaseCreateModelIds;
use super::engine::*;
use crate::game::layouts::{DBaseActor, DWmActor, DWmDemoActor, DaWmKinokoBase, FBase};

/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_6508;
/// `"cobKinokoRed"`
const STR_COBKINOKORED: usize = 0x8081_6518;
/// `"kinoko"`
const STR_KINOKO: usize = 0x8081_6528;
/// `"trunk"`
const STR_TRUNK: usize = 0x8081_6530;
/// `daWmKinokoBase_c`'s vtable.
const VTABLE: u32 = 0x8081_6538;


/// Constructs the shared base of the sibling actor.
///
/// # Original
/// - Ghidra: `FUN_8076b3f0` at `0x8076B3F0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076b3f0_FUN_8076b3f0.c`
///
/// # Arguments
/// * `actor` - storage for the new actor.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Calls `0x800F5FD0`, installs the base vtable `0x80816538`, initialises the
/// manager at `+0x188`, the animation object at `+0x1A8`, the `0x38`-stride
/// array at `+0x1E8` with two elements, and the `+0x264` sub-object, then
/// installs the interface vtable `0x807FEF40` at `+0x258`.
///
/// # Safety
/// `actor` must be writable storage for the object.
///
/// # Confidence
/// high - every vtable, constructor call and store is literal.
pub unsafe fn da_wm_kinoko_base_ctor(actor: usize) -> usize {
    let kinoko_base = DaWmKinokoBase::at(actor);
    abi_call1!(D_WM_DEMO_ACTOR_CT, actor);
    kinoko_base.set_unk_184(0xFFFF_FFFF);
    platform::write_u32(actor + DaWmKinokoBase::OFFSET_VPTR, crate::platform::rel(VTABLE));
    abi_call1!(D_HEAP_ALLOCATOR_CT, kinoko_base.heap_allocator_addr());
    kinoko_base.set_unk_1a4(0);
    abi_call1!(MDL_CT, kinoko_base.model_addr());
    abi_call5!(
        CONSTRUCT_ARRAY,
        actor + 0x1E8,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        2
    );
    kinoko_base.set_unk_25c(0);
    kinoko_base.set_unk_258(0x8032_95D8);
    kinoko_base.set_unk_260(0);
    abi_call1!(M_ALLOCATOR_CT, actor + 0x264);
    kinoko_base.set_unk_280(0);
    kinoko_base.set_unk_258(crate::platform::rel(0x807F_EF40));
    actor
}


/// Destroys the sibling actor's parts and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_8076b4a0` at `0x8076B4A0` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076b4a0_FUN_8076b4a0.c`
///
/// # Arguments
/// * `actor` - the object being destroyed; may be null.
/// * `free` - when positive the storage is released through `0x80162920`.
///
/// # Returns
/// `actor`, so the caller can chain the result.
///
/// # Side effects
/// Releases the `+0x258` sub-object, frees the `+0x1E8` array, tears down the
/// animation object, the manager and the two `+0x158`/`+0x13C` sub-objects, runs
/// the base destructor `0x800F2770` and optionally frees the object.
///
/// # Safety
/// `actor` must be a live object or null.
///
/// # Confidence
/// high - the guard, the seven teardown calls and the optional free are literal.
pub unsafe fn da_wm_kinoko_base_dtor(actor: usize, free: i32) -> usize {
    let kinoko_base = DaWmKinokoBase::at(actor);
    let demo = DWmDemoActor::at(actor);
    if actor != 0 {
        // observed: the C tests `actor + 600 != 0`, which can never be null.
        if actor + 600 != 0 {
            abi_call2!(BANM_DT, actor + 600, 0);
        }
        abi_call4!(0x802D_CA98, actor + 0x1E8, crate::platform::rel(0x8064_B270u32), 0x38, 2);
        abi_call2!(MDL_DT, kinoko_base.model_addr(), 0xFFFF_FFFF);
        abi_call2!(D_HEAP_ALLOCATOR_DT, kinoko_base.heap_allocator_addr(), 0xFFFF_FFFF);
        // observed: the second `actor != 0` test is redundant but literal.
        abi_call2!(SMDL_DT, demo.model_smdl_addr(), 0xFFFF_FFFF);
        abi_call2!(M_HEAP_ALLOCATOR_DT, demo.heap_view_addr(), 0xFFFF_FFFF);
        abi_call2!(D_WM_ACTOR_DT, actor, 0);
        if free > 0 {
            abi_call1!(F_BASE_DL, actor);
        }
    }
    actor
}

/// One-shot model/animation set-up of the `cobKinoko` sibling actor.
///
/// Opens the `+0x188` render block, loads the variant pane named by `+0x28C` and
/// the fixed `cobKinokoRed` pane out of `g3d/model.brres`, builds the body model
/// and its `+0x1A8` animation object, binds the two clips at `+0x1E8`/`+0x220`
/// (`kinoko` and `trunk`) drawn from the `u32[2]` at `+0x288`, builds the
/// eight-part group at `+0x258`, attaches both clips to the group, and releases
/// the animation accessor.
///
/// # Original
/// - Ghidra: `FUN_8076b710` at `0x8076B710` (644 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076b710_FUN_8076b710.c`
///
/// # Arguments
/// * `this` - the actor whose constructor is [`da_wm_kinoko_base_ctor`]; `+0x28C` is the
///   only per-variant input (archive lookup name and body pane name).
///
/// # Returns
/// Nothing (`r3` is left as the `0x800690E0` result and is not read).
///
/// # Side effects
/// Writes `+0x1A4`, `+0x280`, `+0x1A8`, the two clip entries,
/// and the group at `+0x258`.
///
/// # Safety
/// `this` must be a live `cobKinoko` actor with a readable `+0x288` id pair.
///
/// # Confidence
/// high - every pane, string, frame value and call argument is literal; the only
/// `psq` words are the scalar `f31` spill pair through `qr0`.
pub unsafe fn da_wm_kinoko_base_create_model(this: usize) {
    let kinoko_base = DaWmKinokoBase::at(this);
    let fbase = FBase::at(this);
    // 1. Virtual +0x80 on the class vtable at +0x60.
    let vtable = platform::read_u32(this + DaWmKinokoBase::OFFSET_VPTR) as usize;
    let slot = platform::read_u32(vtable + 0x80) as usize;
    abi_call1!(slot, this);

    // 2. Open the render block; the third argument is the *value* at G_GAME_HEAP.
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        kinoko_base.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20,
    );

    // 3./4. Variant pane ("g3d/model.brres") and the fixed cobKinokoRed pane.
    let variant = abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        kinoko_base.unk_28c(),
        crate::platform::rel(STR_G3D_MODEL_BRRES),
    );
    kinoko_base.set_unk_1a4(variant);
    let red = abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(STR_COBKINOKORED),
        crate::platform::rel(STR_G3D_MODEL_BRRES),
    );
    kinoko_base.set_unk_280(red);

    // 5./6. Body model and animation object.
    let mut body = crate::platform::GuestLocal::new( abi_call2!(
        RES_FILE_GET_RES_MDL,
        this + 0x1A4,
        kinoko_base.unk_28c(),
    ));
    abi_call6!(
        MDL_CREATE,
        kinoko_base.model_addr(),
        (body.as_mut_ptr() as *mut u32) as u32,
        kinoko_base.heap_allocator_addr(),
        0x60,
        1,
        0,
    );

    // 7. Two clips at +0x1E8 and +0x220, ids from the u32[2] at +0x288.
    let ids = kinoko_base.unk_288() as usize;
    let mut entry = this + 0x1E8;
    for i in 0..2usize {
        let mut clip = crate::platform::GuestLocal::new( abi_call2!(
            RES_FILE_GET_RES_ANM_CHR,
            this + 0x280,
            WmWordCell::at(ids + RecDaWmKinokoBaseCreateModelIds::OFFSET_UNK_0 + i * 4).value(),
        ));
        let mut model = crate::platform::GuestLocal::new( *body);
        abi_call5!(
            ANM_CHR_CREATE,
            entry,
            (model.as_mut_ptr() as *mut u32) as u32,
            (clip.as_mut_ptr() as *mut u32) as u32,
            kinoko_base.heap_allocator_addr(),
            0,
        );
        abi_call4!(
            ANM_CHR_SET_ANM,
            entry,
            kinoko_base.model_addr(),
            (clip.as_mut_ptr() as *mut u32) as u32,
            1,
        );
        // Current frame 0.0 (0x807CF0D8), end frame +0x210 - 1.0 (0x807CF0DC).
        call_f32_u32(BANM_SET_RATE, 0.0, entry as u32);
        call_f32_u32(
            FANM_SET_FRAME,
            kinoko_base.unk_210() - 1.0,
            entry as u32,
        );
        entry += 0x38;
    }

    // 8. Eight-part group and its animation binding.
    let mut group_model = crate::platform::GuestLocal::new( *body);
    abi_call5!(
        ANM_CHR_BLEND_CREATE,
        this + 0x258,
        (group_model.as_mut_ptr() as *mut u32) as u32,
        8,
        kinoko_base.heap_allocator_addr(),
        0,
    );

    // 9. Attach both clips to the group.
    call_f32_u32x3(ANM_CHR_BLEND_ATTACH, 1.0, (this + 0x258) as u32, 0, (this + 0x1E8) as u32);
    call_f32_u32x3(ANM_CHR_BLEND_ATTACH, 1.0, (this + 0x258) as u32, 1, (this + 0x220) as u32);

    // 10. Release the animation accessor.
    call_f32_u32x2(MDL_SET_ANM, 1.0, kinoko_base.model_addr(), (this + 0x258) as u32);
    abi_call1!(DS_CHR_LIB_RELEASE_ANIM, this + 0x1E8);
    abi_call1!(DS_CHR_LIB_RELEASE_ANIM, this + 0x220);

    // 11. Bind the named clips.
    abi_call4!(DS_CHR_LIB_BIND_ANIM_TO_NODE, kinoko_base.model_addr(), this + 0x1E8, crate::platform::rel(STR_KINOKO), 0);
    abi_call4!(DS_CHR_LIB_BIND_ANIM_TO_NODE, kinoko_base.model_addr(), this + 0x220, crate::platform::rel(STR_TRUNK), 0);

    // 12. Appearance gate.
    if abi_call1!(0x800F_D8A0, this) != 0
        && abi_call1!(0x800F_D8C0, this) == 0
        && abi_call1!(0x800F_D8E0, this) == 0
    {
        call_f32_u32(FANM_SET_FRAME, 0.0, (this + 0x1E8) as u32);
    }

    // 13. Save/player gate: only the first clip's end frame is rewritten.
    if call0_ret(0x800F_D2E0) != 0
        && platform::read_u32(crate::platform::rel(0x8083_278C)) != (fbase.params() & 0xFF)
    {
        call_f32_u32(
            FANM_SET_FRAME,
            kinoko_base.unk_210() - 1.0,
            (this + 0x1E8) as u32,
        );
    }

    // 14. Release the animation object and the render block.
    abi_call1!(0x800F_2A20, kinoko_base.model_addr());
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, kinoko_base.heap_allocator_addr());
}

/// Empty 4-byte body (`blr`).
///
/// # Original
/// - Ghidra: `FUN_8076ba60` at `0x8076BA60` (4 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076ba60_FUN_8076ba60.c`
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
pub unsafe fn noop_8076ba60() {}

/// Rebuilds a second ride family's pose and restarts its model and effects.
///
/// # Original
/// - Ghidra: `FUN_8076b560` at `0x8076B560` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076b560_FUN_8076b560.c`
///
/// # Arguments
/// * `this` - ride object; position `+0xAC..+0xB4`, previous position
///   `+0x128..+0x134`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Loads the model resources through [`da_wm_kinoko_base_create_model`], copies the position into
/// `+0x128/+0x12C/+0x130`, stores `120.0` (`0x807C_F0C8`) at `+0x134`, calls
/// the empty `0x8076_BA60` body and then the untranslated `0x8076B9B0(this)`.
///
/// # Safety
/// `this` must be a live ride object of the [`da_wm_kinoko_base_create_model`] class.
///
/// # Confidence
/// high - the same position-copy/constant template as [`create_antlion_actor_8075aef0`], with the
/// `120.0` literal read from the ELF; `0x8076BA60` is the 4-byte `blr` already
/// transcribed as [`noop_8076ba60`], and `0x8076B9B0` has no Rust body yet, so it
/// is called by address with the observed `this`.
pub unsafe fn create_kinoko_base_actor_8076b560(this: usize) -> u32 {
    let wm = DWmActor::at(this);
    let body = DBaseActor::at(this);
    crate::platform::in_frame(crate::platform::rel(0x8076_B710u32), || da_wm_kinoko_base_create_model(this));
    wm.saved_pos().set_x(body.pos().x());
    wm.saved_pos().set_y(body.pos().y());
    wm.saved_pos().set_z(body.pos().z());
    wm.set_unk_134(platform::read_f32(crate::platform::rel(0x807C_F0C8))); // 120.0
    noop_8076ba60();
    abi_call1!(crate::platform::rel(0x8076_B9B0), this);
    1
}

/// Rebuilds the model matrix of the sibling actor from position and angles.
///
/// Byte-for-byte the same body as [`da_wm_ghost_calc_model`], reached from
/// [`create_kinoko_base_actor_8076b560`] with `r3 = this`.
///
/// # Original
/// - Ghidra: `FUN_8076b9b0` at `0x8076B9B0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8076b9b0_FUN_8076b9b0.c`
/// - Raw words: identical to `0x80763B70` word for word (`lfs` of
///   `0xB4`/`0xB0`/`0xAC`, three `lha` of `0x100`/`0x102`/`0x104`,
///   `bl 0x801C0BD0(+0x7C)`, `bl 0x8016EF50`, `bl 0x8016A170`,
///   `bl 0x8016A150`, `bl 0x8016A1A0`).
/// - Caller: `0x8076B5A8` in `create_kinoko_base_actor_8076b560`, `mr r3,r31` then `bl 0x8076B9B0`.
///
/// # Arguments
/// * `this` - the actor: position at `+0xAC`, matrix at `+0x7C`, angles at
///   `+0x100`, colour/scale at `+0xDC`, animation object at `+0x1A8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the matrix at `+0x7C` and the animation object at `+0x1A8`.
///
/// # Safety
/// `this` must be live and the animation object at `+0x1A8` initialised.
///
/// # Confidence
/// high - the raw words match `0x80763B70` exactly, so the translation is the
/// same body with this address. Declared signature: `fn(this: usize)`.
pub unsafe fn da_wm_kinoko_base_calc_model(this: usize) {
    let kinoko_base = DaWmKinokoBase::at(this);
    let body = DBaseActor::at(this);
    call_f32x3_u32(
        PSMTX_TRANS,
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
        body.matrix_addr(),
    );

    let mut x = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut y = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut z = crate::platform::GuestLocal::new( [0u16; 2]);
    x[0] = body.angle().x() as u16;
    y[0] = body.angle().y() as u16;
    z[0] = body.angle().z() as u16;
    abi_call4!(
        M_MTX_ZX_YROT_M,
        body.matrix_addr(),
        x.as_mut_ptr() as u32,
        y.as_mut_ptr() as u32,
        z.as_mut_ptr() as u32
    );

    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, kinoko_base.model_addr(), body.matrix_addr());
    abi_call2!(SCN_LEAF_SET_SCALE, kinoko_base.model_addr(), body.scale().addr);
    abi_call2!(SCN_LEAF_CALC, kinoko_base.model_addr(), 0);
}
