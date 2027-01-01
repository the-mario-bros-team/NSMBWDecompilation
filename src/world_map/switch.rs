//! `daWmSwitch_c`: the switch actor of the world map, 4 functions.
//!
//! Start at [`da_wm_switch_create_model`] (it loads the model resources). The fields are
//! typed by the [`DaWmSwitch`] view of guest memory
//! (`layouts/worldmap/daWmSwitch_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DBaseActor, DWmDemoActor, DaWmSwitch, SceneA18C, WmAnmChr};
use super::engine::*;

/// `"cobHatenaSwitch"`
const STR_COBHATENASWITCH: usize = 0x8081_8650;
/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_8640;
/// `daWmSwitch_c`'s vtable.
const VTABLE: u32 = 0x8081_8660;


/// `cobHatenaSwitch` constructor: installs the three vtables and sub-objects.
///
/// # Original
/// - Ghidra: `FUN_80782280` at `0x80782280` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80782280_FUN_80782280.c`
///
/// # Arguments
/// - `actor`: freshly allocated `cobHatenaSwitch` object.
///
/// # Returns
/// `actor`, so an allocating wrapper can hand it back.
///
/// # Side effects
/// Runs the base constructor `0x800F5FD0`, then constructs the `+0x188`,
/// `+0x1A4`, `+0x1B0` and `+0x1F4` sub-objects and writes the vtables
/// `0x80818660`, `0x807E3E98`, `0x803295D8` and `0x80329578`.
///
/// # Safety
/// `actor` must be writable for at least `0x214` bytes.
///
/// # Confidence
/// high - every offset, vtable and call is literal; `0x800F5FD0` loses its
/// `this` in the export, as in the other constructors of this file.
pub unsafe fn da_wm_switch_ctor(actor: usize) -> usize {
    let switch = DaWmSwitch::at(actor);
    abi_call1!(D_WM_DEMO_ACTOR_CT, actor);
    switch.set_unk_184(0xFFFF_FFFF);
    platform::write_u32(actor + DaWmSwitch::OFFSET_VPTR, crate::platform::rel(VTABLE));
    abi_call1!(D_HEAP_ALLOCATOR_CT, switch.heap_allocator_addr());
    abi_call1!(SMDL_CT, switch.model_addr());
    abi_call1!(FANM_CT, switch.chr_anim_addr());
    switch.set_unk_1ec(0);
    platform::write_u32(switch.chr_anim_addr() as usize, crate::platform::rel(0x807E_3E98));
    switch.set_unk_1e8(0x8032_95D8);
    switch.set_unk_1f0(0);
    abi_call1!(M_ALLOCATOR_CT, actor + 0x1F4);
    switch.set_unk_210(0);
    switch.set_unk_1e8(0x8032_9578);
    actor
}


/// Rebuilds the model matrix from the position and the three Euler angles.
///
/// # Original
/// - Ghidra: `FUN_807828C0` at `0x807828C0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807828c0_FUN_807828c0.c`
///
/// # Arguments
/// - `actor`: `cobHatenaSwitch` object with position `+0xAC`, matrix `+0x7C`,
///   angles `+0x100` and draw adapter `+0x1A4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the matrix, sets the three angles, copies it into the adapter and
/// enables the adapter with `0x8016A1A0(adapter, 0)`.
///
/// # Safety
/// `actor` must be live and the `+0x1A4` adapter constructed.
///
/// # Confidence
/// medium - the angle writes and adapter calls are literal; `0x801C0BD0`
/// prints only its matrix argument, so the three position words it loads are
/// reconstructed as the lost `f32` arguments (same shape as `set_big_shell_part_transform_80650d40`).
pub unsafe fn da_wm_switch_calc_model(actor: usize) {
    let switch = DaWmSwitch::at(actor);
    let body = DBaseActor::at(actor);
    let mut angle_x = crate::platform::GuestLocal::new(body.angle().x() as u16);
    let mut angle_y = crate::platform::GuestLocal::new(body.angle().y() as u16);
    let mut angle_z = crate::platform::GuestLocal::new(body.angle().z() as u16);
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
        (angle_x.as_mut_ptr() as *mut u16) as u32,
        (angle_y.as_mut_ptr() as *mut u16) as u32,
        (angle_z.as_mut_ptr() as *mut u16) as u32,
    );
    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, switch.model_addr(), body.matrix_addr());
    abi_call2!(SCN_LEAF_SET_SCALE, switch.model_addr(), body.scale().addr);
    abi_call2!(SCN_LEAF_CALC, switch.model_addr(), 0);
}

/// Handles the `0x5E` event by flushing the sound slot or arming `+0x139`.
///
/// # Original
/// - Ghidra: `FUN_80782970` at `0x80782970` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80782970_FUN_80782970.c`
///
/// # Arguments
/// * `this` - `cobHatenaSwitch` object; gate byte `+0x214`, vtable at `+0x60`.
/// * `id` - event id; `-1` is ignored.
/// * `flag` - when non-zero and `id == 0x5E`, the door flag is forwarded.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For `id == 0x5E` calls `0x800EEFF0(slot, doorflag, 0)` when `+0x214` is
/// set, then dispatches vtable slot `+0x68` when `0x800EF230(slot)` is
/// non-zero; otherwise writes `1` to `+0x139`.
///
/// # Safety
/// `this` must be live and `[0x8042A18C]` must hold the live sound owner.
///
/// # Confidence
/// high - the `-1`/`0x5E` cases, the `0xBF8`/`0x1A0` slot arithmetic, the
/// vtable slot `+0x68` and the `+0x139` store are literal.
pub unsafe fn handle_switch_event_80782970(this: usize, id: i32, flag: i32) {
    let switch = DaWmSwitch::at(this);
    let demo = DWmDemoActor::at(this);
    if id == -1 {
        return;
    }
    if flag != 0 && id == 0x5E && switch.unk_214() != 0 {
        // 0x807829B0: the door flag is fetched before the manager word is loaded.
        let door_flag = get_field_380_0_807ba850() as u32;
        let manager = platform::read_u32(0x8042_A18C) as usize;
        let manager_obj = SceneA18C::at(manager);
        let slot = manager + manager_obj.unk_338c() as usize * 0xBF8 + 0x1A0;
        abi_call3!(D_WM_MAP_MODEL_PLAY_SWITCH_ANIM, slot, door_flag, 0);
    }
    if id == 0x5E {
        let manager = platform::read_u32(0x8042_A18C) as usize;
        let manager_obj2 = SceneA18C::at(manager);
        let slot = manager + manager_obj2.unk_338c() as usize * 0xBF8 + 0x1A0;
        if abi_call1!(D_WM_MAP_MODEL_IS_SWITCH_ANIM_STOP, slot) != 0 {
            let vtable = platform::read_u32(this + DaWmSwitch::OFFSET_VPTR) as usize;
            let method = platform::read_u32(vtable + 0x68) as usize;
            abi_call1!(method, this);
        }
    } else {
        demo.set_unk_139(1);
    }
}

/// Builds the three model adapters of the `cobHatenaSwitch` actor.
///
/// Creates the resource accessor at `+0x188`, loads `g3d/model.brres` through
/// `0x800DF180`, binds `cobHatenaSwitch` into the model adapter at `+0x1A4`
/// (slot `0x18` of its vtable), builds the animation object at `+0x1E8`
/// (`0x224`-byte record) and the frame object at `+0x1B0`, then releases the
/// temporary accessor.
///
/// # Original
/// - Ghidra: `FUN_807826b0` at `0x807826B0` (516 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807826b0_FUN_807826b0.c`
///
/// # Arguments
/// * `this` - live `daHatenaSwitch_c`-family actor; the accessor is built at
///   `+0x188`, `+0x1A4` holds the model adapter, `+0x1E8` the animation and
///   `+0x1B0` the frame object, `+0x214` selects the start phase and `+0x1D8`
///   supplies a duration when that byte is set.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates the accessor and both adapters through `0x800690C0`/`0x800DF180`/
/// `0x80239E30`/`0x8023A270`, writes `+0x1A4`, `+0x1E4`, and calls the vtable
/// slot at `0x18` of the `+0x1A4` adapter four times.
///
/// # Safety
/// `this` must be live, the main.dol resource manager at `G_RES_MNG` valid,
/// and the `cobHatenaSwitch`/`g3d/model.brres` strings mounted.
///
/// # Confidence
/// high - every offset, the `0x224` record size and the two string addresses
/// (`0x80818640` = `g3d/model.brres`, `0x80818650` = `cobHatenaSwitch`) are
/// literal; the vtable slot call is a plain `vmethod1` on the `+0x1A4` member.
pub unsafe fn da_wm_switch_create_model(this: usize) {
    let switch = DaWmSwitch::at(this);
    // 0x800690C0 constructs the resource accessor; G_GAME_HEAP is a main.dol
    // allocator handle and 0x20 the alignment.
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        switch.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20
    );

    // observed: the loader takes the manager field at G_RES_MNG + 4 and the
    // (resource, archive) string pair.
    let mut resource = crate::platform::GuestLocal::new( abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(STR_COBHATENASWITCH),
        crate::platform::rel(STR_G3D_MODEL_BRRES)
    ));
    let mut model = crate::platform::GuestLocal::new( abi_call2!(
        RES_FILE_GET_RES_MDL,
        (resource.as_mut_ptr() as *mut u32) as u32,
        crate::platform::rel(STR_COBHATENASWITCH)
    ));
    abi_call6!(
        SMDL_CREATE,
        switch.model_addr(),
        (model.as_mut_ptr() as *mut u32) as u32,
        switch.heap_allocator_addr(),
        0x224,
        1,
        0
    );
    // observed: 0x80818638 is a pointer slot that also names `cobHatenaSwitch`.
    let mut animation = crate::platform::GuestLocal::new( abi_call2!(
        RES_FILE_GET_RES_ANM_TEX_SRT,
        (resource.as_mut_ptr() as *mut u32) as u32,
        platform::read_u32(crate::platform::rel(0x8081_8638))
    ));
    abi_call6!(
        ANM_TEX_SRT_CREATE,
        this + 0x1E8,
        (model.as_mut_ptr() as *mut u32) as u32,
        (animation.as_mut_ptr() as *mut u32) as u32,
        switch.heap_allocator_addr(),
        0,
        1
    );
    vmethod1(this + 0x1A4, 0x18, (this + 0x1E8) as u32);
    abi_call3!(ANM_TEX_SRT_SET_PLAY_MODE, this + 0x1E8, 1, 0);
    if switch.unk_214() == 0 {
        call_f32_u32x2(
            ANM_TEX_SRT_SET_FRAME,
            platform::read_f32(crate::platform::rel(0x807C_F81C)),
            (this + 0x1E8) as u32,
            0,
        );
    } else {
        // observed: the frame maximum stays in `f1` for the frame setter.
        let last = call_u32x2_f32(ANM_TEX_SRT_GET_FRAME_MAX, (this + 0x1E8) as u32, 0);
        call_f32_u32x2(
            ANM_TEX_SRT_SET_FRAME,
            last,
            (this + 0x1E8) as u32,
            0,
        );
    }
    call_f32_u32x2(
        ANM_TEX_SRT_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807C_F81C)),
        (this + 0x1E8) as u32,
        0,
    );
    vmethod1(this + 0x1A4, 0x18, (this + 0x1E8) as u32);

    let mut frame = crate::platform::GuestLocal::new( abi_call2!(
        RES_FILE_GET_RES_ANM_CHR,
        (resource.as_mut_ptr() as *mut u32) as u32,
        platform::read_u32(crate::platform::rel(0x8081_8638))
    ));
    abi_call5!(
        ANM_CHR_CREATE,
        switch.chr_anim_addr(),
        (model.as_mut_ptr() as *mut u32) as u32,
        (frame.as_mut_ptr() as *mut u32) as u32,
        switch.heap_allocator_addr(),
        0
    );
    WmAnmChr::at(switch.chr_anim_addr() as usize).set_unk_34(1);
    if switch.unk_214() == 0 {
        call_f32_u32(
            FANM_SET_FRAME,
            platform::read_f32(crate::platform::rel(0x807C_F81C)),
            switch.chr_anim_addr(),
        );
    } else {
        call_f32_u32(FANM_SET_FRAME, WmAnmChr::at(switch.chr_anim_addr() as usize).unk_28(), switch.chr_anim_addr());
    }
    call_f32_u32(
        BANM_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807C_F81C)),
        switch.chr_anim_addr(),
    );
    vmethod1(this + 0x1A4, 0x18, switch.chr_anim_addr());
    abi_call1!(0x800F_2A20, switch.model_addr());
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, switch.heap_allocator_addr());
}
