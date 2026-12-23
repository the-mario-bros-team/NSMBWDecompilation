//! `daWmAntlion_c`: an antlion in the world-map desert (`cobAntlion` model), 4
//! functions.
//!
//! Start at [`da_wm_antlion_ctor`] (the constructor). The fields are typed by the
//! [`DaWmAntlion`] view of guest memory
//! (`layouts/worldmap/daWmAntlion_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use super::engine::*;
use crate::game::layouts::{DBaseActor, DWmActor, DWmDemoActor, DaWmAntlion};

/// `"cobAntlion"`
const STR_COBANTLION: usize = 0x8081_4400;
/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_43F0;


/// Constructor for the 0x7A8-byte HUD/model holder.
///
/// Chains the base constructors (`0x800F5FD0`, then `0x800F6F40` on `+0x184`)
/// while swapping the vtable at `+0x60` from `0x8031BF68` to `0x80814410`, then
/// builds the four sub-objects at `+0x6E8`, `+0x704`, `+0x744` and `+0x788`,
/// installing the sub-vtables `0x807E3E98`, `0x803295D8` and `0x80329578` and
/// clearing the words at `+0x780`, `+0x784` and `+0x7A4`.
///
/// # Original
/// - Ghidra: `FUN_8075ada0` at `0x8075ADA0` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075ada0_FUN_8075ada0.c`
///
/// # Arguments
/// * `this` - raw storage of at least `0x7A8` bytes, zeroed by the caller.
///
/// # Returns
/// `this`, as the constructor convention requires.
///
/// # Side effects
/// Calls five constructors and writes seven words.
///
/// # Safety
/// `this` must point to `0x7A8` writable bytes; the sub-object constructors
/// expect their own storage to be untouched.
///
/// # Confidence
/// high - the vtable constants and offsets are literal and appear in the same
/// order as the store/`bl` sequence.
pub unsafe fn da_wm_antlion_ctor(this: usize) -> usize {
    let antlion = DaWmAntlion::at(this);
    abi_call1!(D_WM_DEMO_ACTOR_CT, this);
    platform::write_u32(this + DaWmAntlion::OFFSET_VPTR, 0x8031_BF68);
    abi_call1!(0x800F_6F40, this + 0x184);
    platform::write_u32(this + DaWmAntlion::OFFSET_VPTR, crate::platform::rel(0x8081_4410));
    abi_call1!(D_HEAP_ALLOCATOR_CT, this + 0x6E8);
    abi_call1!(MDL_CT, this + 0x704);
    abi_call1!(FANM_CT, this + 0x744);

    antlion.set_unk_780(0);
    antlion.set_unk_744(crate::platform::rel(0x807E_3E98));
    antlion.set_unk_77c(0x8032_95D8);
    antlion.set_unk_784(0);

    abi_call1!(M_ALLOCATOR_CT, this + 0x788);
    antlion.set_unk_7a4(0);
    antlion.set_unk_77c(0x8032_9578);

    this
}


/// Drives the `+0x744` slider of an actor from button events `0x48`/`0x4A`.
///
/// `0x801680C0` reads the slider, `0x801680E0` writes it, and `0x80169020`
/// reports whether it settled. A press of `0x48` (with the class query at vtable
/// slot `+0x70` returning non-negative) pushes the slider to `1.0`; a press of
/// `0x4A` pulls it to `-1.0` when it is still positive. Both messages then call
/// the actor's vtable slot `+0x68` once the slider reaches zero or reports
/// completion, and `0x4A` additionally re-zeros it. Any other message raises
/// the byte at `+0x139`.
///
/// # Original
/// - Ghidra: `FUN_8075b2b0` at `0x8075B2B0` (336 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075b2b0_FUN_8075b2b0.c`
///
/// # Arguments
/// * `this` - live actor; vtable at `+0x60`, slider at `+0x744`, flag `+0x139`.
/// * `message` - button/message id; `-1` means "nothing held".
/// * `pressed` - non-zero while the message is an active press.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the slider at `+0x744`, may raise the byte at `+0x139`, and calls
/// vtable slots `+0x70` and `+0x68`.
///
/// # Safety
/// `this` must be live and its vtable at `+0x60` must hold both slots.
///
/// # Confidence
/// high - all four constants are read out of the REL: `0x807CEB9C = 0.0`,
/// `0x807CEBA0 = 1.0`, `0x807CEBA4 = -1.0`; `0x801680C0` returns in `f1`
/// (`lfs`-visible at `0x8075B328`), `0x801680E0` takes the value in `f1` and the
/// object in `r3`, and `0x80169020` returns the `u32` tested at `0x8075B374`.
/// The branch polarities come from the raw `fcmpo`/`fcmpu` + `bc 4,1`/`bc 12,2`
/// pairs, not from the export.
pub unsafe fn drive_antlion_animation_for_cut_8075b2b0(this: usize, message: i32, pressed: u32) {
    let demo = DWmDemoActor::at(this);
    let slider = this + 0x744;

    if message == -1 {
        return;
    }

    if pressed != 0 {
        if message == 0x48 {
            // observed: vtable slot +0x70 returns the class query in r3, tested
            // signed against zero (`cmpi cr0,3` + `bc 12,0`).
            if (actor_method0(this, 0x70) as i32) >= 0 {
                // observed: 1.0 = 0x807CEBA0.
                call_f32_u32(BANM_SET_RATE, 1.0f32, slider as u32);
            }
        } else if message == 0x4A
            && call_f32_1(BANM_GET_RATE, slider as u32) > 0.0f32
        {
            // observed: -1.0 = 0x807CEBA4; `fcmpo` + `bc 4,1` skips unless the
            // slider is strictly above zero.
            call_f32_u32(BANM_SET_RATE, -1.0f32, slider as u32);
        }
    }

    if message == 0x48 {
        let value = call_f32_1(BANM_GET_RATE, slider as u32);
        if value == 0.0f32 || abi_call1!(FANM_IS_STOP, slider) != 0 {
            actor_method0(this, 0x68);
        }
    } else if message == 0x4A {
        let value = call_f32_1(BANM_GET_RATE, slider as u32);
        if value == 0.0f32 || abi_call1!(FANM_IS_STOP, slider) != 0 {
            actor_method0(this, 0x68);
            // observed: 0.0 = 0x807CEB9C; the reset happens after the slot call.
            call_f32_u32(BANM_SET_RATE, 0.0f32, slider as u32);
        }
    } else {
        demo.set_unk_139(1);
    }
}

/// Loads the `cobAntlion` BRRES and builds its three pane bindings.
///
/// # Original
/// - Ghidra: `FUN_8075b040` at `0x8075B040` (440 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075b040_FUN_8075b040.c`
///
/// # Arguments
/// * `this` - live `cobAntlion` actor: resource accessor `+0x6E8`, model part
///   `+0x704`, animation `+0x744`, second animation `+0x77C`, visible byte
///   `+0x778`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds a resource accessor at `+0x6E8`, loads `g3d/model.brres` under the
/// model name `cobAntlion` from the stage archive, constructs the model part
/// and two animation bindings, applies the `0.0` start times, and marks the
/// actor visible.
///
/// # Safety
/// `this` must be a live actor and the main.dol resource manager at
/// `G_RES_MNG` initialised.
///
/// # Confidence
/// high - both resource strings, the static pointer words at `0x808143DC`/
/// `0x808143EC`, every sub-object offset and both `0.0` loads from
/// `0x807CEB9C` are literal; the two `bcctr` sites are the `+0x18` slot of the
/// `+0x704` part, called with the part as receiver.
pub unsafe fn da_wm_antlion_create_model(this: usize) {
    let antlion = DaWmAntlion::at(this);
    // unknown: 0x800690C0 constructs a resource accessor; G_GAME_HEAP is a
    // main.dol arena handle and 0x20 the alignment.
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        this + 0x6E8,
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20
    );

    // unknown: 0x800DF180 loads a BRRES from the current stage archive.
    let mut resource = crate::platform::GuestLocal::new( abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(STR_COBANTLION),
        crate::platform::rel(STR_G3D_MODEL_BRRES)
    ));

    let mut model = crate::platform::GuestLocal::new( abi_call2!(RES_FILE_GET_RES_MDL, (resource.as_mut_ptr() as *mut u32) as u32, crate::platform::rel(STR_COBANTLION)));
    // unknown: 0x80169D90 constructs one model-part adapter.
    abi_call6!(
        MDL_CREATE,
        this + 0x704,
        (model.as_ptr() as *const u32) as u32,
        this + 0x6E8,
        0x224,
        1,
        0
    );

    let mut appear = crate::platform::GuestLocal::new( abi_call2!(
        RES_FILE_GET_RES_ANM_CHR,
        (resource.as_mut_ptr() as *mut u32) as u32,
        platform::read_u32(crate::platform::rel(0x8081_43DC))
    ));
    abi_call5!(
        ANM_CHR_CREATE,
        this + 0x744,
        (model.as_ptr() as *const u32) as u32,
        (appear.as_ptr() as *const u32) as u32,
        this + 0x6E8,
        0
    );
    antlion.set_unk_778(1);
    call_f32_u32(BANM_SET_RATE, platform::read_f32(crate::platform::rel(0x807C_EB9C)), (this + 0x744) as u32);
    call_f32_u32(FANM_SET_FRAME, platform::read_f32(crate::platform::rel(0x807C_EB9C)), (this + 0x744) as u32);
    vmethod1(this + 0x704, 0x18, (this + 0x744) as u32);

    let mut walk = crate::platform::GuestLocal::new( abi_call2!(
        RES_FILE_GET_RES_ANM_TEX_SRT,
        (resource.as_mut_ptr() as *mut u32) as u32,
        platform::read_u32(crate::platform::rel(0x8081_43EC))
    ));
    abi_call6!(
        ANM_TEX_SRT_CREATE,
        this + 0x77C,
        (model.as_ptr() as *const u32) as u32,
        (walk.as_ptr() as *const u32) as u32,
        this + 0x6E8,
        0,
        1
    );
    vmethod1(this + 0x704, 0x18, (this + 0x77C) as u32);
    abi_call3!(ANM_TEX_SRT_SET_PLAY_MODE, this + 0x77C, 0, 0);
    call_f32_u32x2(ANM_TEX_SRT_SET_RATE, platform::read_f32(crate::platform::rel(0x807C_EB9C)), (this + 0x77C) as u32, 0);
    call_f32_u32x2(ANM_TEX_SRT_SET_FRAME, platform::read_f32(crate::platform::rel(0x807C_EB9C)), (this + 0x77C) as u32, 0);
    vmethod1(this + 0x704, 0x18, (this + 0x77C) as u32);
    abi_call1!(0x800F_2A20, this + 0x704);
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, this + 0x6E8);
}

/// Rebuilds the ride pose, snaps the previous position and restarts the model.
///
/// # Original
/// - Ghidra: `FUN_8075aef0` at `0x8075AEF0` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075aef0_FUN_8075aef0.c`
///
/// # Arguments
/// * `this` - ride object; position `+0xAC..+0xB4`, previous position
///   `+0x128..+0x134`, class vtable `+0x60`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Loads the ride resources through [`da_wm_antlion_create_model`], copies the three position
/// floats to `+0x128/+0x12C/+0x130`, stores `100.0` (`0x807C_EB98`) at
/// `+0x134`, then dispatches class virtual slot `+0xC8` with `this`.
///
/// # Safety
/// `this` must be a live ride object with a valid `+0x60` vtable.
///
/// # Confidence
/// high - the three `lfs`/`stfs` pairs, the `100.0` literal and the
/// `+0x60`/`+0xC8` dispatch are literal; the vtable lives at `+0x60`, so
/// [`actor_method0`] is the right helper.
pub unsafe fn create_antlion_actor_8075aef0(this: usize) -> u32 {
    let wm = DWmActor::at(this);
    let body = DBaseActor::at(this);
    crate::platform::in_frame(crate::platform::rel(0x8075_B040u32), || da_wm_antlion_create_model(this));
    wm.saved_pos().set_x(body.pos().x());
    wm.saved_pos().set_y(body.pos().y());
    wm.saved_pos().set_z(body.pos().z());
    wm.set_unk_134(platform::read_f32(crate::platform::rel(0x807C_EB98))); // 100.0
    actor_method0(this, 0xC8);
    1
}
