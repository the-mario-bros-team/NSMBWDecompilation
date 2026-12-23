//! `daWmPakkunHead_c`: the Piranha Plant head of the world map, 14 functions.
//!
//! Start at [`da_wm_pakkun_head_create_model`] (it loads the model resources). The fields are
//! typed by the [`DaWmPakkunHead`] view of guest memory
//! (`layouts/worldmap/daWmPakkunHead_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::RecAdvanceGrowthScaleRow;
use crate::game::layouts::RecApplyPlacementOffsetBase;
use crate::game::layouts::WmByteCell;
use crate::game::layouts::{DBaseActor, DInfo, DWmDemoActor, DaWmPakkunHead, FBase};
use super::engine::*;

/// Data table at `0x807D_0038`, indexed by `arm_growth_timer_if_first_clear_807948a0`.
const TBL_807D0038: usize = 0x807D_0038;

/// Data table at `0x807D_004C`, indexed by `da_wm_pakkun_head_create_model`.
const TBL_807D004C: usize = 0x807D_004C;

/// Data table at `0x8081_B4D4`, indexed by `arm_growth_timer_if_first_clear_807948a0`.
const TBL_8081B4D4: usize = 0x8081_B4D4;

/// Data table at `0x8081_B504`, indexed by `arm_growth_timer_if_first_clear_807948a0`.
const TBL_8081B504: usize = 0x8081_B504;

/// Data table at `0x8081_B564`, indexed by `da_wm_pakkun_head_create_model`.
const TBL_8081B564: usize = 0x8081_B564;

/// Data table at `0x8081_B584`, indexed by `da_wm_pakkun_head_create_model`.
const TBL_8081B584: usize = 0x8081_B584;

/// Data table at `0x8081_B5BC`, indexed by `apply_placement_offset_80794630`.
const TBL_8081B5BC: usize = 0x8081_B5BC;

/// `"cobTsuta"`
const STR_COBTSUTA: usize = 0x8081_B5A0;
/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_B590;


/// Builds the vine/ivy actor (`cobTsuta`) in caller-provided storage.
///
/// Installs the class vtable `0x8081B5D8` at `+0x60` after writing `-1` to
/// `+0x184`, initialises the `+0x18C` render block, clears
/// `+0x1A8`, initialises the two motion holders `+0x1AC`/`+0x1EC`, builds three
/// 0x38-byte elements at `+0x22C`, installs the `0x803295D8`/`&0x807FEF40`
/// interface at `+0x2D4` and `0x803295D8`/`0x80329578` at `+0x2FC`, clears
/// `+0x324`, and installs the third vtable `0x8081B650` with a back-pointer at
/// `+0x348`/`+0x34C`.
///
/// # Original
/// - Ghidra: `FUN_80793d60` at `0x80793D60` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80793d60_FUN_80793d60.c`
///
/// # Arguments
/// * `object` - pre-allocated actor object.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Writes four vtable groups and runs six embedded constructors.
///
/// # Safety
/// `object` must point to writable storage of this class.
///
/// # Confidence
/// medium - every store and call is literal; `0x800F5FD0` is printed without
/// its `this` argument and `+0x348` is a second vtable installed last.
pub unsafe fn da_wm_pakkun_head_ctor(object: usize) -> usize {
    let pakkun_head = DaWmPakkunHead::at(object);
    // observed: Ghidra drops the `this` argument of 0x800F5FD0.
    abi_call1!(D_WM_DEMO_ACTOR_CT, object);
    pakkun_head.set_unk_184(0xFFFF_FFFF);
    platform::write_u32(object + DaWmPakkunHead::OFFSET_VPTR, crate::platform::rel(0x8081_B5D8));
    // unknown: 0x80069020 initialises the +0x18C render block.
    abi_call1!(D_HEAP_ALLOCATOR_CT, pakkun_head.heap_allocator_addr());
    pakkun_head.set_unk_1a8(0);
    abi_call1!(MDL_CT, pakkun_head.model_addr());
    abi_call1!(MDL_CT, pakkun_head.model_2_addr());
    abi_call5!(CONSTRUCT_ARRAY, object + 0x22C, crate::platform::rel(0x806F_0060u32), crate::platform::rel(0x8064_B270u32), 0x38, 3);
    pakkun_head.set_unk_2d8(0);
    pakkun_head.set_unk_2d4(0x8032_95D8);
    pakkun_head.set_unk_2dc(0);
    abi_call1!(M_ALLOCATOR_CT, object + 0x2E0);
    pakkun_head.set_unk_2fc(0x8032_95D8);
    pakkun_head.set_unk_2d4(crate::platform::rel(0x807F_EF40));
    pakkun_head.set_unk_300(0);
    pakkun_head.set_unk_304(0);
    abi_call1!(M_ALLOCATOR_CT, object + 0x308);
    pakkun_head.set_unk_2fc(0x8032_9578);
    pakkun_head.set_unk_324(0);
    pakkun_head.set_unk_348(crate::platform::rel(0x8081_B650));
    pakkun_head.set_unk_34c(object as u32);
    object
}


/// Destroys the vine actor, its interface objects and optionally its storage.
///
/// Restores the class vtable, destroys the `+0x350` sub-object through virtual
/// slot `+0x08`, releases the two interfaces at `+0x2FC` and `+0x2D4`,
/// destroys the three-element array at `+0x22C` and the two motion holders,
/// runs the base destructor `0x800F2770`, and calls the allocator free
/// `0x80162920` when `free > 0`.
///
/// # Original
/// - Ghidra: `FUN_80793e90` at `0x80793E90` (268 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80793e90_FUN_80793e90.c`
///
/// # Arguments
/// * `this` - actor to destroy, or null.
/// * `free` - positive to release the object storage.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs eight releases and possibly frees the object.
///
/// # Safety
/// `this` must be null or a fully constructed actor.
///
/// # Confidence
/// high - every receiver, slot, constant and guard is literal; the nested
/// `this != 0` test inside the body is a redundant inline test and is kept.
pub unsafe fn da_wm_pakkun_head_dtor(this: usize, free: i32) -> usize {
    let pakkun_head = DaWmPakkunHead::at(this);
    let demo = DWmDemoActor::at(this);
    if this != 0 {
        let owned = pakkun_head.unk_350() as usize;
        platform::write_u32(this + DaWmPakkunHead::OFFSET_VPTR, crate::platform::rel(0x8081_B5D8));
        if owned != 0 {
            vmethod1(owned, 8, 1);
        }
        abi_call2!(ANM_TEX_SRT_DT, this + 0x2FC, 0xFFFF_FFFF);
        if this + 0x2D4 != 0 {
            abi_call2!(BANM_DT, this + 0x2D4, 0);
        }
        abi_call4!(0x802D_CA98, this + 0x22C, crate::platform::rel(0x8064_B270u32), 0x38, 3);
        abi_call2!(MDL_DT, pakkun_head.model_2_addr(), 0xFFFF_FFFF);
        abi_call2!(MDL_DT, pakkun_head.model_addr(), 0xFFFF_FFFF);
        abi_call2!(D_HEAP_ALLOCATOR_DT, pakkun_head.heap_allocator_addr(), 0xFFFF_FFFF);
        abi_call2!(SMDL_DT, demo.model_smdl_addr(), 0xFFFF_FFFF);
        abi_call2!(M_HEAP_ALLOCATOR_DT, demo.heap_view_addr(), 0xFFFF_FFFF);
        abi_call2!(D_WM_ACTOR_DT, this, 0);
        if free > 0 {
            abi_call1!(F_BASE_DL, this);
        }
    }
    this
}

/// Loads `cobTsuta` with its three panes, its body attachments and its clips.
///
/// Opens the `+0x18C` render block, stores the archive handle at `+0x1A8`,
/// binds the model into `+0x1AC` and a second pane into `+0x1EC`, then for each
/// of three entries binds the pane from `0x8081B564[i]` into the array at
/// `+0x22C`, writes the byte from `0x807D004C` into `+0x260 + i * 0x38`,
/// applies both float setters and attaches the `0x8081B584[i]` body when it is
/// non-null. It then builds the `+0x2FC` clip from `cobTsuta`, the `+0x2D4`
/// eight-slot group, and links the three animations.
///
/// # Original
/// - Ghidra: `FUN_80794190` at `0x80794190` (624 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80794190_FUN_80794190.c`
///
/// # Arguments
/// * `this` - live vine actor; Ghidra prints no parameters and recovers the
///   object through the `0x802DCD60` register-save thunk.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates the archive and eight NW4R sub-objects and writes `+0x18C`,
/// `+0x1A8`, `+0x1AC`, `+0x1EC`, `+0x22C`, `+0x260` bytes, `+0x2D4`, `+0x2FC`.
///
/// # Safety
/// `this` must be a constructed actor, the resource manager at `G_RES_MNG`
/// must be initialised and the two name tables must be readable.
///
/// # Confidence
/// medium - the strides, counts, both tables and the conditional body attach
/// are literal; the callees are unnamed NW4R helpers and `0x807D005C` is a
/// single-precision constant that Ghidra prints as `(double)`.
pub unsafe fn da_wm_pakkun_head_create_model(this: usize) {
    let pakkun_head = DaWmPakkunHead::at(this);
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        pakkun_head.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20
    );
    let archive = abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(STR_COBTSUTA),
        crate::platform::rel(STR_G3D_MODEL_BRRES)
    );
    pakkun_head.set_unk_1a8(archive);
    let model = crate::platform::GuestLocal::new( abi_call2!(RES_FILE_GET_RES_MDL, this + 0x1A8, crate::platform::rel(STR_COBTSUTA)));
    abi_call6!(
        MDL_CREATE,
        pakkun_head.model_addr(),
        (model.as_ptr() as *const u32) as u32,
        pakkun_head.heap_allocator_addr(),
        0x224,
        1,
        0
    );
    abi_call6!(
        MDL_CREATE,
        pakkun_head.model_2_addr(),
        (model.as_ptr() as *const u32) as u32,
        pakkun_head.heap_allocator_addr(),
        0x20,
        1,
        0
    );
    for index in 0..3usize {
        let animation = this + 0x22C + index * 0x38;
        let mut clip = crate::platform::GuestLocal::new( abi_call2!(
            RES_FILE_GET_RES_ANM_CHR,
            this + 0x1A8,
            platform::read_u32(crate::platform::rel(TBL_8081B564) + index * 4)
        ));
        let mut pair = crate::platform::GuestLocal::new( [*model, *clip]);
        abi_call5!(
            ANM_CHR_CREATE,
            animation,
            (pair.as_mut_ptr().add(0) as *mut u32) as u32,
            (clip.as_mut_ptr() as *mut u32) as u32,
            pakkun_head.heap_allocator_addr(),
            0
        );
        WmByteCell::at(this + DaWmPakkunHead::OFFSET_UNK_260 + index * 0x38).set_value(
            platform::read_u32(crate::platform::rel(TBL_807D004C) + index * 4) as u8,
        );
        call_f32_u32(
            BANM_SET_RATE,
            platform::read_f32(crate::platform::rel(0x807D_0058)),
            animation as u32,
        );
        call_f32_u32(
            FANM_SET_FRAME,
            platform::read_f32(crate::platform::rel(0x807D_0058)),
            animation as u32,
        );
        let body = platform::read_u32(crate::platform::rel(TBL_8081B584) + index * 4);
        if body != 0 {
            abi_call1!(DS_CHR_LIB_RELEASE_ANIM, animation);
            abi_call4!(DS_CHR_LIB_BIND_ANIM_TO_NODE, pakkun_head.model_addr(), animation, body, 1);
        }
    }
    let mut model_clip = crate::platform::GuestLocal::new( abi_call2!(RES_FILE_GET_RES_ANM_TEX_SRT, this + 0x1A8, crate::platform::rel(STR_COBTSUTA)));
    let mut model_pair = crate::platform::GuestLocal::new( [*model, *model_clip]);
    abi_call6!(
        ANM_TEX_SRT_CREATE,
        this + 0x2FC,
        (model_pair.as_mut_ptr().add(0) as *mut u32) as u32,
        (model_clip.as_mut_ptr() as *mut u32) as u32,
        pakkun_head.heap_allocator_addr(),
        0,
        1
    );
    abi_call3!(ANM_TEX_SRT_SET_PLAY_MODE, this + 0x2FC, 0, 0);
    call_f32_u32x2(
        ANM_TEX_SRT_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807D_005C)),
        (this + 0x2FC) as u32,
        0,
    );
    call_f32_u32x2(
        ANM_TEX_SRT_SET_FRAME,
        platform::read_f32(crate::platform::rel(0x807D_0058)),
        (this + 0x2FC) as u32,
        0,
    );
    let mut group = crate::platform::GuestLocal::new( [*model]);
    abi_call5!(
        ANM_CHR_BLEND_CREATE,
        this + 0x2D4,
        (group.as_mut_ptr().add(0) as *mut u32) as u32,
        8,
        pakkun_head.heap_allocator_addr(),
        0
    );
    call_f32_u32x3(
        ANM_CHR_BLEND_ATTACH,
        platform::read_f32(crate::platform::rel(0x807D_005C)),
        (this + 0x2D4) as u32,
        0,
        (this + 0x22C) as u32,
    );
    call_f32_u32x3(
        ANM_CHR_BLEND_ATTACH,
        platform::read_f32(crate::platform::rel(0x807D_005C)),
        (this + 0x2D4) as u32,
        2,
        (this + 0x29C) as u32,
    );
    vmethod1(this + 0x1AC, 0x18, (this + 0x2D4) as u32);
    vmethod1(this + 0x1AC, 0x18, (this + 0x2FC) as u32);
    vmethod1(this + 0x1EC, 0x18, (this + 0x264) as u32);
    abi_call1!(0x800F_2A20, pakkun_head.model_addr());
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, pakkun_head.heap_allocator_addr());
}

/// Resets the vine actor's four animation objects to their rest pose.
///
/// # Original
/// - Ghidra: `FUN_80794400` at `0x80794400` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80794400_FUN_80794400.c`
///
/// # Arguments
/// * `this` - live vine actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four virtual calls: slot `+0x1C` on `+0x1AC`, slot `+0x14` on `+0x22C`,
/// `+0x29C` and `+0x2FC`.
///
/// # Safety
/// `this` must be live and all four sub-objects constructed.
///
/// # Confidence
/// high - the four receivers and their slots are literal.
pub unsafe fn update_vine_models_80794400(this: usize) {
    vmethod0(this + 0x1AC, 0x1C);
    vmethod0(this + 0x22C, 0x14);
    vmethod0(this + 0x29C, 0x14);
    vmethod0(this + 0x2FC, 0x14);
}

/// Writes the vine actor's transform and attaches it to the given interface.
///
/// Builds the transform at `+0x7C` from the position at `+0xAC..+0xB4`, applies
/// the three halfword rotation components at `+0x100..+0x104`, then binds the
/// matrix and the scale block `+0xDC` into the interface passed by the caller
/// (the actor's `+0x1AC` animation for the first pass).
///
/// # Original
/// - Ghidra: `FUN_80794480` at `0x80794480` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80794480_FUN_80794480.c`
///
/// # Arguments
/// * `this` - live vine actor.
/// * `iface` - animation object that receives the transform.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites `+0x7C` and pushes it into `iface`.
///
/// # Safety
/// `this` must be a live actor and `iface` an initialised animation object.
///
/// # Confidence
/// medium - the halfword vectors and the three interface calls are literal;
/// Ghidra prints only the matrix argument of `0x801C0BD0`, whose three position
/// floats are recovered the same way as in `0x80791610`.
pub unsafe fn da_wm_pakkun_head_calc_model(this: usize, iface: usize) {
    let body = DBaseActor::at(this);
    let source_x = body.angle().x() as u16;
    let source_y = body.angle().y() as u16;
    let source_z = body.angle().z() as u16;

    // observed: the three float locals in the C body are the position
    // arguments of 0x801C0BD0; Ghidra lost them and printed only the matrix.
    call_f32x3_u32(
        PSMTX_TRANS,
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
        body.matrix_addr(),
    );

    // observed: each local is a two-halfword slot; the C sets only element 0.
    let mut x = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut y = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut z = crate::platform::GuestLocal::new( [0u16; 2]);
    x[0] = source_x;
    y[0] = source_y;
    z[0] = source_z;
    abi_call4!(
        M_MTX_ZX_YROT_M,
        body.matrix_addr(),
        x.as_mut_ptr() as u32,
        y.as_mut_ptr() as u32,
        z.as_mut_ptr() as u32
    );

    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, iface, body.matrix_addr());
    abi_call2!(SCN_LEAF_SET_SCALE, iface, body.scale().addr);
    abi_call2!(SCN_LEAF_CALC, iface, 0);
}

/// Initialises the vine actor: places it, sets the colour and clears `+0x32C`.
///
/// Applies the per-class placement offset, rebuilds the pose through
/// `0x807946D0`, writes the word `0x8081B4EC` to the three colour components at
/// `+0xDC..+0xE4`, and clears `+0x32C`.
///
/// # Original
/// - Ghidra: `FUN_80794540` at `0x80794540` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80794540_FUN_80794540.c`
///
/// # Arguments
/// * `this` - live vine actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Moves the actor, rebuilds its pose, writes the colour and clears a counter.
///
/// # Safety
/// `this` must be a constructed actor.
///
/// # Confidence
/// medium - the stores and three calls are literal; Ghidra prints the first
/// call `0x80794630` without its argument, which its own export proves is the
/// object, so it is re-supplied here.
pub unsafe fn init_vine_actor_80794540(this: usize) {
    let body = DBaseActor::at(this);
    // observed: the call prints no arguments; 0x80794630's export takes `this`.
    crate::platform::in_frame(crate::platform::rel(0x8079_4630u32), || apply_placement_offset_80794630(this));
    // unknown: 0x807946D0 rebuilds the panes from the class tables.
    abi_call1!(crate::platform::rel(0x8079_46D0), this);
    let colour = platform::read_u32(crate::platform::rel(0x8081_B4EC));
    body.scale().set_x(f32::from_bits(colour));
    body.scale().set_y(f32::from_bits(colour));
    body.scale().set_z(f32::from_bits(colour));
    // unknown: 0x80794590 clears the +0x32C counter.
    abi_call1!(crate::platform::rel(0x8079_4590), this);
}

/// Moves the vine actor by its per-class placement offset.
///
/// The low byte of `+0x04` selects a record in the `0x8081B4F0` table; the
/// first three floats of the 0x1C-byte record are added to the position at
/// `+0xAC..+0xB4`. Before that, `0x801006E0` registers the name from
/// `0x8081B5BC[index]` at the position.
///
/// # Original
/// - Ghidra: `FUN_80794630` at `0x80794630` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80794630_FUN_80794630.c`
///
/// # Arguments
/// * `this` - live vine actor whose `+0x04` low byte selects the record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xAC..+0xB4` and registers a name with `0x801006E0`.
///
/// # Safety
/// `this` must be a live actor and the two tables readable.
///
/// # Confidence
/// medium - the index, stride and three component offsets are literal; the
/// float type of the table entries is inferred from the float addition, and the
/// row stride 0x1C is confirmed by `0x807948A0` reading the same table.
pub unsafe fn apply_placement_offset_80794630(this: usize) {
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    let index = (fbase.params() & 0xFF) as usize;
    abi_call3!(
        DA_WM_MAP_GET_NODE_POS,
        platform::read_u32(0x8042_A18C),
        platform::read_u32(crate::platform::rel(TBL_8081B5BC) + index * 4), // unknown: name pointer
        this + 0xAC
    );
    let base = crate::platform::rel(0x8081_B4F0) + index * 0x1C;
    body.pos().set_x(body.pos().x() + platform::read_f32(base));
    body.pos().set_y(body.pos().y() + RecApplyPlacementOffsetBase::at(base).unk_4());
    body.pos().set_z(body.pos().z() + RecApplyPlacementOffsetBase::at(base).unk_8());
}

/// Arms the placement timer when the course currently holds a matching record.
///
/// The low byte of `+0x04` selects one of the `0x1C`-byte records of
/// `0x8081B4F0` (the same table the vine actor at `0x80794630` uses). The name
/// pointer at `0x8081B4D4[index]` is resolved, the per-class flag byte
/// `0x807D0038[index]` chooses between the two course queries `0x800FAE80` and
/// `0x800FAF70`, and on a hit the record's low countdown
/// `0x8081B504[index * 0x1C]` is copied into `+0x330` before `+0x344` is set.
///
/// # Original
/// - Ghidra: `FUN_807948a0` at `0x807948A0` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807948a0_FUN_807948a0.c`
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The prologue `bl` returns no
///   value; `mr r31,r3` and `lwz r5,4(r3)` use the incoming actor.
///
/// # Arguments
/// * `actor` - the actor this callback runs for, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x344` and, on a hit, `+0x330`; runs two global queries.
///
/// # Safety
/// `actor` must be live and the two tables readable.
///
/// # Confidence
/// medium - the index, stride and both query branches are literal; the role of
/// the flag byte and of the two course queries is inferred from their use.
pub unsafe fn arm_growth_timer_if_first_clear_807948a0(actor: usize) {
    let pakkun_head = DaWmPakkunHead::at(actor);
    let fbase = FBase::at(actor);
    let variant = (fbase.params() & 0xFF) as usize;
    let name = abi_call1!(
        D_WM_LIB_GET_COURSE_NO_FROM_POINT_NAME,
        platform::read_u32(crate::platform::rel(TBL_8081B4D4) + variant * 4)
    );
    let board = platform::read_u32(0x8042_9F7C) as usize;
    let info = DInfo::at(board);
    let per_player = platform::read_u8(crate::platform::rel(TBL_807D0038) + variant) != 0;
    pakkun_head.set_unk_344((0) as i32);
    let key = info.unk_44();
    let player = platform::read_u8(0x8042_A24D) as u32;
    let hit = if per_player {
        abi_call3!(D_WM_LIB_IS_COURSE_FIRST_OMOTE_CLEAR, player, name, key) != 0
    } else {
        abi_call3!(D_WM_LIB_IS_COURSE_FIRST_URA_CLEAR, player, name, key) != 0
    };
    if hit {
        let count = platform::read_u16(crate::platform::rel(TBL_8081B504) + variant * 0x1C) as i16 as i32;
        pakkun_head.set_unk_330(count);
        pakkun_head.set_unk_344((1) as i32);
    }
}

/// Clears the `+0x32C` word.
///
/// # Original
/// - Ghidra: `FUN_80794590` at `0x80794590` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80794590_FUN_80794590.c`
///
/// # Arguments
/// * `this` - live actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0` to `+0x32C`; the sibling `init_vine_actor_80794540` writes the same field
/// after its placement pass.
///
/// # Safety
/// `this + 0x32C` must be writable.
///
/// # Confidence
/// high - the single store is literal.
pub unsafe fn set_unk_32c_80794590(this: usize) {
    let pakkun_head = DaWmPakkunHead::at(this);
    pakkun_head.set_unk_32c(0);
}

// ---------------------------------------------------------------------------
// Wave 135: 0x8079 planner-bucket bodies (0x80793E50..0x8079ED20)
// ---------------------------------------------------------------------------

/// Runs a bulk operation on a non-empty buffer and returns the buffer.
///
/// # Original
/// - Ghidra: `FUN_80793e50` at `0x80793E50` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80793e50_FUN_80793e50.c`
///
/// # Arguments
/// * `this` - buffer pointer, returned unchanged.
/// * `count` - element count; the call is skipped when it is not positive.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// One call when both guards pass.
///
/// # Safety
/// `this` must be null or a buffer of `count` elements for `0x802B9280`.
///
/// # Confidence
/// medium - both guards and the return value are literal; the callee contract
/// is not described by this REL.
pub unsafe fn free_buffer_bulk_80793e50(this: usize, count: i32) -> usize {
    if this != 0 && count > 0 {
        // unknown: 0x802B9280 processes `count` items starting at `this`.
        abi_call2!(0x802B_9280, this, count);
    }
    this
}

/// Returns the World-7 course node's scaled ramp mean.
///
/// Same algorithm as [`forward_to_course_ramp_mean_80763290`] on the World-7 table at `0x8081B4EC`
/// (stride `0x1C`, three records): `1.7` scale with the ramps `90..210/30`,
/// `190..310/30` and `290..410/30`. The caller `0x807946D0` uses the result
/// with `0x80794BF0` to drive the node's `+0x264` animation element.
///
/// # Original
/// - Ghidra: `FUN_80794c00` at `0x80794C00` (780 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80794c00_FUN_80794c00.c`
///
/// # Arguments
/// * `this` - course node; the low byte of the kind word at `+0x04` selects the
///   record.
///
/// # Returns
/// The mean of the ramp in `f1`.
///
/// # Side effects
/// None; leaf body.
///
/// # Safety
/// `this + 4` must be readable.
///
/// # Confidence
/// high - the record table (`1.7f`, `90/210/30`, `190/310/30`, `290/410/30`),
/// the `0x1C` stride and the `0x18`/`0x1A`/`0x1C` halfword offsets were read
/// from `work/rels/elf/d_basesNP.elf`.
pub unsafe fn forward_to_course_ramp_mean_80794c00(this: usize) -> f32 {
    let fbase = FBase::at(this);
    course_ramp_mean(fbase.params(), crate::platform::rel(0x8081_B4EC), 0x1C, 0x18)
}

/// Advances the `cobTsuta` growth scale, one call per frame.
///
/// Five-state driver of the ivy actor whose record table starts at `0x8081B4EC`
/// (stride `0x1C`). State 0 runs the begin callback and skips the common tail.
/// State 1 counts `+0x330` down and moves to state 2. State 2 applies the record
/// scale to both animation elements, loads the countdown from
/// `end - start`, submits effect tag `62` and moves to state 3. State 3
/// cross-fades channel B from the record scale to the `0x80794BF0` result. State 4
/// zeroes channel A, copies the result into channel B and runs the finish
/// callback. States 1-4 then run the shared tail.
///
/// # Original
/// - Ghidra: `FUN_80794980` at `0x80794980` (624 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80794980_FUN_80794980.c`
///
/// # Arguments
/// * `this` - the plant actor; state `+0x344`, countdown `+0x330`, record index
///   in the low byte of `+0x004`, scale channels `+0x22C`/`+0x29C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes both scale channels, the countdown and state, submits effect `62`, and
/// brackets the `0x80794480` call with the `+0x340` latch (0 then 1).
///
/// # Safety
/// `this` must be live; `+0x004 & 0xFF` must be a valid record index (the
/// original performs no bound check).
///
/// # Confidence
/// medium - the five arms, the record table and all constants are literal; the
/// only softness is that the record `+0x1C` fade halfword aliases the next
/// row's first word (all three read `30`).
pub unsafe fn advance_growth_scale_80794980(this: usize) {
    let pakkun_head = DaWmPakkunHead::at(this);
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    let state = pakkun_head.unk_344();
    let kind = (fbase.params() & 0xFF) as usize;
    let row = crate::platform::rel(0x8081_B4EC) + kind * 0x1C;

    match state {
        0 => {
            // vtable `+0x60`, slot `+0x68`; state 0 jumps straight to the epilogue.
            actor_method0(this, 0x68);
            return;
        }
        1 => {
            if pakkun_head.unk_330() < 1 {
                pakkun_head.set_unk_344(2);
            } else {
                let left = pakkun_head.unk_330() - 1;
                pakkun_head.set_unk_330(left);
            }
        }
        2 => {
            let scale = RecAdvanceGrowthScaleRow::at(row).unk_10();
            call_f32_u32(BANM_SET_RATE, scale, (this + 0x22C) as u32);
            call_f32_u32(BANM_SET_RATE, scale, (this + 0x29C) as u32);
            let start = RecAdvanceGrowthScaleRow::at(row).unk_18() as i16 as i32;
            let end = RecAdvanceGrowthScaleRow::at(row).unk_1a() as i16 as i32;
            pakkun_head.set_unk_330(end - start);
            // 0x80105240(base, tag, transform, action); `base` is the effect
            // manager cell 0x8042A27C, whose *contents* is the first argument.
            abi_call4!(
                D_WM_SE_MANAGER_PLAY_SOUND,
                platform::read_u32(0x8042_A27C),
                0x3E,
                body.pos().addr,
                1,
            );
            pakkun_head.set_unk_344(3);
        }
        3 => {
            if pakkun_head.unk_330() < 1 {
                pakkun_head.set_unk_344(4);
            } else {
                let left = pakkun_head.unk_330() - 1;
                pakkun_head.set_unk_330(left);
                let fade = RecAdvanceGrowthScaleRow::at(row).unk_1c() as i16 as i32;
                if left <= fade {
                    // t runs 0 -> 1 as the countdown falls from `fade` to 0.
                    let t = (fade - left) as f32 / fade as f32;
                    let scale = RecAdvanceGrowthScaleRow::at(row).unk_10();
                    call_f32_u32(BANM_SET_RATE, (1.0 - t) * scale, (this + 0x22C) as u32);
                    let target = get_synced_animation_rate_80794bf0(this);
                    call_f32_u32(
                        BANM_SET_RATE,
                        (1.0 - t) * scale + t * target,
                        (this + 0x29C) as u32,
                    );
                }
            }
        }
        4 => {
            // 0x807D0058 is 0.0f.
            call_f32_u32(BANM_SET_RATE, 0.0, (this + 0x22C) as u32);
            let value = get_synced_animation_rate_80794bf0(this);
            call_f32_u32(BANM_SET_RATE, value, (this + 0x29C) as u32);
            actor_method0(this, 0x68);
        }
        _ => {}
    }

    // Common tail, states 1-4 only.
    // observed: 0x80168080's f1 (the `+0x22C` frame) is still in f1 for
    // 0x80168FE0 on `+0x264`.
    let frame = crate::platform::guest_fn!(0x8016_8080usize, fn(u32) -> f32)((this + 0x22C) as u32);
    crate::platform::guest_fn!(0x8016_8FE0usize, fn(u32, f32))((this + 0x264) as u32, frame);
    // observed: 0x807D0058 (0.0f), not 0x807D005C; the spec prose had 1.0 here.
    call_f32_u32(BANM_SET_RATE, 0.0, (this + 0x264) as u32);
    let element = this + 0x1EC;
    vmethod0(element, 0x1C);
    pakkun_head.set_unk_340(0);
    abi_call2!(crate::platform::rel(0x8079_4480), this, element);
    pakkun_head.set_unk_340(1);
}

/// Returns the growth height of a `cobTsuta` actor from its handle.
///
/// A 12-byte leaf: loads the float at `+0x2C4`, the handle at `+0x350` and tail
/// calls `0x80102DB0`, which returns the value in `f1`.
///
/// # Original
/// - Ghidra: `FUN_80794bf0` at `0x80794BF0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80794bf0_FUN_80794bf0.c`
///
/// # Arguments
/// * `this` - the plant actor; value `+0x2C4`, handle `+0x350`.
///
/// # Returns
/// The `0x80102DB0` result as a single-precision float.
///
/// # Safety
/// `this` must be live and `+0x350` a handle the callee accepts.
///
/// # Confidence
/// high - the two loads and the tail call are the whole body.
pub unsafe fn get_synced_animation_rate_80794bf0(this: usize) -> f32 {
    let pakkun_head = DaWmPakkunHead::at(this);
    call_u32_f32_ret_f32(
        D_WM_BGM_SYNC_GET_ANM_RATE,
        pakkun_head.unk_350(),
        pakkun_head.unk_2c4(),
    )
}

/// Rebuilds the ivy/vine actor's four panes from the class tables.
///
/// The low byte of `+0x04` selects a record index. The class name from
/// `0x8081B4D4[index]` is resolved through `0x800F9530` and the per-class flag
/// byte `0x807D0038[index]` picks one of the two course-query pairs. On a hit
/// the ramp mean [`forward_to_course_ramp_mean_80794c00`] and the growth height [`get_synced_animation_rate_80794bf0`] replace
/// the default `0.0` (the word at `0x807D0058`).
///
/// # Original
/// - Ghidra: `FUN_807946d0` at `0x807946D0` (452 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807946d0_FUN_807946d0.c`
///
/// # Arguments
/// * `this` - live `cobTsuta` vine actor; `+0x04` selects the record, the
///   interface object lives at `+0x1EC` and the panes at `+0x22C`/`+0x264`/
///   `+0x29C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the two interpolation slots of the `+0x264` pane, calls the
/// `+0x1EC` vtable slot `+0x1C`, toggles `+0x340` around [`da_wm_pakkun_head_calc_model`],
/// writes the `+0x22C` and `+0x29C` panes and runs the two `0x800FADxx`
/// course queries.
///
/// # Safety
/// `this` must be a constructed actor; the two REL tables, the board object at
/// `0x80429F7C` and the interface at `+0x1EC` must be live.
///
/// # Confidence
/// high - the record index (`+0x04` low byte), the `0x8081B4D4`/`0x807D0038`
/// tables, the two query pairs and the five pane writes were checked against
/// the raw words; Ghidra's `ldexpf`/`unaff_GQR0` noise is absent from the
/// machine code (the two `psq_st` pairs are plain `f32` spills).
pub unsafe fn rebuild_vine_animations_807946d0(this: usize) {
    let pakkun_head = DaWmPakkunHead::at(this);
    let fbase = FBase::at(this);
    let variant = (fbase.params() & 0xFF) as usize;
    let name = abi_call1!(
        D_WM_LIB_GET_COURSE_NO_FROM_POINT_NAME,
        platform::read_u32(crate::platform::rel(TBL_8081B4D4) + variant * 4)
    );
    let mut ramp = platform::read_f32(crate::platform::rel(0x807D_0058));
    let mut growth = ramp;
    let board = platform::read_u32(0x8042_9F7C) as usize;
    let info = DInfo::at(board);
    let player = platform::read_u8(0x8042_A24D) as u32;
    let kind = platform::read_u8(crate::platform::rel(TBL_807D0038) + variant);
    if kind == 1 {
        if abi_call2!(D_WM_LIB_IS_COURSE_OMOTE_CLEAR, player, name) != 0
            && abi_call3!(D_WM_LIB_IS_COURSE_FIRST_OMOTE_CLEAR, player, name, info.unk_44()) == 0
        {
            ramp = crate::platform::in_frame(crate::platform::rel(0x8079_4C00u32), || forward_to_course_ramp_mean_80794c00(this));
            growth = get_synced_animation_rate_80794bf0(this);
        }
    } else if kind == 0
        && abi_call2!(D_WM_LIB_IS_COURSE_URA_CLEAR, player, name) != 0
        && abi_call3!(D_WM_LIB_IS_COURSE_FIRST_URA_CLEAR, player, name, info.unk_44()) == 0
    {
        ramp = crate::platform::in_frame(crate::platform::rel(0x8079_4C00u32), || forward_to_course_ramp_mean_80794c00(this));
        growth = get_synced_animation_rate_80794bf0(this);
    }

    call_f32_u32(FANM_SET_FRAME, ramp, (this + 0x264) as u32);
    call_f32_u32(
        BANM_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807D_0058)),
        (this + 0x264) as u32,
    );
    // observed: the C calls the vtable word at `+0x1EC` with `this + 0x1EC`.
    vmethod0(this + 0x1EC, 0x1C);
    pakkun_head.set_unk_340(0);
    crate::platform::in_frame(crate::platform::rel(0x8079_4480u32), || da_wm_pakkun_head_calc_model(this, this + 0x1EC));
    pakkun_head.set_unk_340(1);
    call_f32_u32(FANM_SET_FRAME, ramp, (this + 0x22C) as u32);
    call_f32_u32(
        BANM_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807D_0058)),
        (this + 0x22C) as u32,
    );
    call_f32_u32(
        FANM_SET_FRAME,
        platform::read_f32(crate::platform::rel(0x807D_0058)),
        (this + 0x29C) as u32,
    );
    call_f32_u32(BANM_SET_RATE, growth, (this + 0x29C) as u32);
}
