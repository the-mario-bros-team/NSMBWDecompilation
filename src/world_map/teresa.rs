//! `daWmTeresa_c`: the Boo of the world map (`teresa` model), 18 functions.
//!
//! Start at [`da_wm_teresa_create_model`] (it loads the model resources). The fields are
//! typed by the [`DaWmTeresa`] view of guest memory
//! (`layouts/worldmap/daWmTeresa_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::RecRunSwitchClosingStatesPtrAtActor0x434;
use crate::game::layouts::RecRunSwitchOpeningStatesPtrAtActor0x434;
use crate::game::layouts::WmByteCell;
use crate::game::layouts::{DBaseActor, DWmDemoActor, DaWmTeresa, FBase, Rec807836f0State, RetResMdlGetResNode8023b300, WmTeresaUnk430, WmTeresaUnk434};
use super::engine::*;

/// Data table at `0x807C_F85C`, indexed by `da_wm_teresa_create_model`.
const TBL_807CF85C: usize = 0x807C_F85C;

/// Data table at `0x807C_F868`, indexed by `da_wm_teresa_create_model`.
const TBL_807CF868: usize = 0x807C_F868;

/// `"skl_root"`
const STR_SKL_ROOT: usize = 0x8081_8884;
/// `"teresaA"`
const STR_TERESAA: usize = 0x8081_8808;
/// `"teresa_otherA"`
const STR_TERESA_OTHERA: usize = 0x8081_8810;
/// `"teresaB"`
const STR_TERESAB: usize = 0x8081_8820;
/// `"wait"`
const STR_WAIT: usize = 0x8081_8834;
/// `"wait_otherA1"`
const STR_WAIT_OTHERA1: usize = 0x8081_883C;
/// `"shay_teresaB"`
const STR_SHAY_TERESAB: usize = 0x8081_884C;
/// `"teresa"`
const STR_TERESA: usize = 0x8081_887C;
/// `"g3d/teresa.brres"`
const STR_G3D_TERESA_BRRES: usize = 0x8081_8868;


/// `cobHatenaSwitch` constructor: installs the two vtables and four adapters.
///
/// # Original
/// - Ghidra: `FUN_80782b20` at `0x80782B20` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80782b20_FUN_80782b20.c`
///
/// # Arguments
/// * `this` - freshly allocated `cobHatenaSwitch` storage.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs `0x800F5FD0(this)`, stores vtables `0x80818908` at `+0x60` and
/// `0x80818978` at `+0x188`, links `+0x18C` back to `this`, clears `+0x1AC`,
/// and constructs the `0x40`/`0x38`/`0x2C`/`0x2C`-byte adapters at `+0x1B0`,
/// `+0x270`, `+0x318` and `+0x39C` through `0x802DC9A0`.
///
/// # Safety
/// `this` must be writable for at least `0x3C8` bytes.
///
/// # Confidence
/// medium - every offset, size, count and callback address is literal;
/// `0x800F5FD0` loses its `this` in the export, reconstructed as in the other
/// constructors of this file.
pub unsafe fn da_wm_teresa_ctor(this: usize) -> usize {
    let teresa = DaWmTeresa::at(this);
    abi_call1!(D_WM_DEMO_ACTOR_CT, this);
    platform::write_u32(this + DaWmTeresa::OFFSET_VPTR, crate::platform::rel(0x8081_8908));
    teresa.set_unk_188(crate::platform::rel(0x8081_8978));
    teresa.set_unk_18c(this as u32);
    abi_call2!(D_HEAP_ALLOCATOR_CT, this + 0x190, crate::platform::rel(0x8081_8978u32));
    teresa.set_unk_1ac(0);
    abi_call5!(
        CONSTRUCT_ARRAY,
        this + 0x1B0,
        0x8016_9CD0,
        0x8016_9D20,
        0x40,
        3
    );
    abi_call5!(
        CONSTRUCT_ARRAY,
        this + 0x270,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        3
    );
    abi_call5!(
        CONSTRUCT_ARRAY,
        this + 0x318,
        crate::platform::rel(0x806F_3080u32),
        0x8016_5E70,
        0x2C,
        3
    );
    abi_call5!(
        CONSTRUCT_ARRAY,
        this + 0x39C,
        crate::platform::rel(0x806C_9590u32),
        0x8016_6A70,
        0x2C,
        3
    );
    this
}


/// Releases the two sub-objects at `+0x1B0` and `+0x318`.
///
/// # Original
/// - Ghidra: `FUN_807832B0` at `0x807832B0` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807832b0_FUN_807832b0.c`
///
/// # Arguments
/// - `actor`: `cobHatenaSwitch` object with sub-objects at `+0x1B0` and
///   `+0x318`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls vtable slot `+0x1C` on `+0x1B0` and slot `+0x14` on `+0x318`.
///
/// # Safety
/// Both sub-objects must be constructed and their vtables readable.
///
/// # Confidence
/// high - both slots and both receivers are literal.
pub unsafe fn call_member_1b0_slot_1c_and_318_slot_14_807832b0(actor: usize) {
    vmethod0(actor + 0x1B0, 0x1C);
    vmethod0(actor + 0x318, 0x14);
}

/// Clears the `cobHatenaSwitch` state word at `+0x424`.
///
/// # Original
/// - Ghidra: `FUN_80783520` at `0x80783520` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80783520_FUN_80783520.c`
///
/// # Arguments
/// - `actor`: `cobHatenaSwitch` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0` to `+0x424` (the two-state "pressed" flag).
///
/// # Safety
/// `actor + 0x424` must be writable.
///
/// # Confidence
/// high - the single store is literal.
pub unsafe fn set_unk_424_80783520(actor: usize) {
    let teresa = DaWmTeresa::at(actor);
    teresa.set_unk_424(0);
}

/// Arms the switch: runs the reset at `0x807837F0` and sets `+0x424` to `1`.
///
/// # Original
/// - Ghidra: `FUN_80783540` at `0x80783540` (52 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80783540_FUN_80783540.c`
///
/// # Arguments
/// - `actor`: `cobHatenaSwitch` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x807837F0` (the panel reset that also rewrites `+0x10C`,
/// `+0x42C` and the position) and stores `1` at `+0x424`.
///
/// # Safety
/// `actor` must be live and its model already loaded.
///
/// # Confidence
/// high - the call and the store are literal.
pub unsafe fn call_807837f0_and_set_unk_424_80783540(actor: usize) {
    let teresa = DaWmTeresa::at(actor);
    abi_call1!(crate::platform::rel(0x8078_37F0), actor);
    teresa.set_unk_424(1);
}

/// Reads the position of the `+0x430` model with the switch-height offset.
///
/// # Original
/// - Ghidra: `FUN_80783890` at `0x80783890` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80783890_FUN_80783890.c`
///
/// # Arguments
/// - `out`: three `f32` destination.
/// - `actor`: object whose `+0x430` word points at the model transform.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `out[0..3]`; subtracts `130.0f` from z and adds `70.0f` to y.
///
/// # Safety
/// `out` must be writable for 12 bytes and `+0x430` must point at a model
/// with a position at `+0xAC`.
///
/// # Confidence
/// high - every load, constant and store is literal.
pub unsafe fn read_switch_model_position_80783890(out: *mut f32, actor: usize) {
    let teresa = DaWmTeresa::at(actor);
    let model = teresa.unk_430() as usize;
    let model_obj = WmTeresaUnk430::at(model);
    let x = model_obj.unk_ac();
    let z = model_obj.unk_b4() - platform::read_f32(crate::platform::rel(0x8081_87C0));
    let y = WmTeresaUnk430::at(teresa.unk_430() as usize).unk_b0()
        + platform::read_f32(crate::platform::rel(0x8081_87BC));
    platform::write_f32(out as usize, x);
    platform::write_f32(out as usize + (1) * 4, y);
    platform::write_f32(out as usize + (2) * 4, z);
}

/// Full reset of the switch: base reset plus `+0x450 = 0`.
///
/// # Original
/// - Ghidra: `FUN_80783990` at `0x80783990` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80783990_FUN_80783990.c`
///
/// # Arguments
/// - `actor`: `cobHatenaSwitch` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800F6CB0`, [`set_unk_424_80783520`] and stores `0` at `+0x450`.
///
/// # Safety
/// `actor` must be live and its base actor state initialised.
///
/// # Confidence
/// high - the call order and the store are literal.
pub unsafe fn reset_switch_state_80783990(actor: usize) {
    let teresa = DaWmTeresa::at(actor);
    // observed: 0x800F6CB0 is called with no printed arguments; the actor is
    // passed explicitly, as in the other callers in this file.
    abi_call1!(0x800F_6CB0, actor);
    set_unk_424_80783520(actor);
    teresa.set_unk_450(0);
}

/// Selects the switch's "appear" state by storing `8` at `+0x450`.
///
/// # Original
/// - Ghidra: `FUN_80783CD0` at `0x80783CD0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80783cd0_FUN_80783cd0.c`
///
/// # Arguments
/// - `actor`: `cobHatenaSwitch` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `8` to `+0x450`, the first case of the state machine at
/// `0x80783CE0`.
///
/// # Safety
/// `actor + 0x450` must be writable.
///
/// # Confidence
/// high - the single store is literal.
pub unsafe fn set_unk_450_80783cd0(actor: usize) {
    let teresa = DaWmTeresa::at(actor);
    teresa.set_unk_450(8);
}

// ---------------------------------------------------------------------------
// Wave 115, group 2: the `cobHatenaSwitch` variant setup and its 0x08..0x10
// state tail (0x80783400..0x80783CE0)
//
// Wave 66 translated the constructor, matrix writer and `+0x424`/`+0x450`
// setters of this switch; these bodies are the per-variant model spawn, the
// `skl_root` bind and the two halves of the state machine. The `+0x450` word
// selects the behaviour, `+0x43C` is a countdown and `+0x438` the per-frame
// angle step, all literal in both exports.
// ---------------------------------------------------------------------------

/// Sets up the switch variant selected by the low nibble of `+0x04`.
///
/// # Original
/// - Ghidra: `FUN_80783400` at `0x80783400` (284 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80783400_FUN_80783400.c`
///
/// # Arguments
/// - `actor`: the switch object; variant byte `+0x04`, model at `+0x430`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the pool word `0x808187A8` into the colour triple
/// `+0xDC..+0xE4`, allocates the `0x281` model with `0x80162D50`, then runs
/// one of three variant paths: the plain reset [`call_807837f0_and_set_unk_424_80783540`], the
/// position-shifted path (calls the truncated body `0x80783590`, offsets the
/// position by `0x808187AC..0x808187B4`, sets the angle `0x808187CE`) or the
/// reset [`set_unk_424_80783520`] that also clears `+0x124`.
///
/// # Safety
/// `actor` must be live and writable.
///
/// # Confidence
/// medium - all stores and constants are literal; `0x80783590` is a truncated
/// export and the class identity is inferred from the wave-66 header.
pub unsafe fn setup_switch_variant_80783400(actor: usize) {
    let teresa = DaWmTeresa::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    let colour = platform::read_u32(crate::platform::rel(0x8081_87A8));
    body.scale().set_x(f32::from_bits(colour));
    body.scale().set_y(f32::from_bits(colour));
    body.scale().set_z(f32::from_bits(colour));
    let model = abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x281, 0);
    teresa.set_unk_430(model);

    match fbase.params() & 0xF {
        0 => {
            crate::platform::in_frame(crate::platform::rel(0x8078_3540u32), || call_807837f0_and_set_unk_424_80783540(actor));
            teresa.set_unk_428((0) as i32);
        }
        1 => {
            // unknown: 0x80783590 is a 32-byte export truncated at its second
            // store; it is called by address exactly as the C does.
            abi_call1!(crate::platform::rel(0x8078_3590), actor);
            teresa.set_unk_428((2) as i32);
            body.pos().set_x(body.pos().x() + platform::read_f32(crate::platform::rel(0x8081_87AC)));
            body.pos().set_y(body.pos().y() + platform::read_f32(crate::platform::rel(0x8081_87B0)));
            body.pos().set_z(body.pos().z() + platform::read_f32(crate::platform::rel(0x8081_87B4)));
            body.angle().set_y((platform::read_u16(crate::platform::rel(0x8081_87CE))) as i16);
            abi_call2!(0x800F_6410, actor, 0x8037_7DEC);
        }
        2 => {
            set_unk_424_80783520(actor);
            let value = platform::read_u32(crate::platform::rel(0x807C_F878));
            body.set_draw_enabled(false);
            body.scale().set_x(f32::from_bits(value));
            body.scale().set_y(f32::from_bits(value));
            body.scale().set_z(f32::from_bits(value));
            teresa.set_unk_428((0) as i32);
        }
        _ => {}
    }
}

/// Binds the `skl_root` node of the switch model and applies the saved offset.
///
/// # Original
/// - Ghidra: `FUN_807836F0` at `0x807836F0` (244 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807836f0_FUN_807836f0.c`
///
/// # Arguments
/// - `actor`: object whose `+0x04` word points at the per-variant state.
/// - `_unused`: second argument, not read by the export.
/// - `node`: the NW4R node whose root is looked up.
/// - `resource`: the BRRES resource searched for `skl_root`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves the resource's root offset (`0x8023B300`), searches
/// `skl_root` (`0x802E1AB4`) and, when not found, either records the node
/// translation at `+0x444` or restores it through `0x80241BE0`; finally lifts
/// the x rotation by `0x807CF87C` through `0x80241710`/`0x80241AA0`.
///
/// # Safety
/// `node` must be a live node and the state pointer at `actor + 4` readable.
///
/// # Confidence
/// medium - the branch structure and calls are literal; the two rotation
/// helpers are identified only by address.
pub unsafe fn bind_skl_root_offset_807836f0(actor: usize, _unused: u32, node: usize, resource: usize) {
    let fbase = FBase::at(actor);
    let root = abi_call2!(RES_MDL_GET_RES_NODE_8023B300, resource, _unused) as usize;
    let root_obj = RetResMdlGetResNode8023b300::at(root);
    let node_base = if root_obj.unk_8() == 0 {
        0
    } else {
        root + root_obj.unk_8() as usize
    };
    if abi_call2!(0x802E_1AB4, node_base, crate::platform::rel(STR_SKL_ROOT)) == 0 {
        let state = fbase.params() as usize;
        if Rec807836f0State::at(state).unk_440() == 0 {
            let mut translation = crate::platform::GuestLocal::new( [0u32; 3]);
            abi_call2!(CHR_ANM_RESULT_GET_TRANSLATE, node, translation.as_mut_ptr() as u32);
            Rec807836f0State::at(state).set_unk_444(translation[0]);
            Rec807836f0State::at(state).set_unk_448(translation[1]);
            Rec807836f0State::at(state).set_unk_44c(translation[2]);
        } else {
            let mut saved = crate::platform::GuestLocal::new( [
                Rec807836f0State::at(state).unk_444(),
                Rec807836f0State::at(state).unk_448(),
                Rec807836f0State::at(state).unk_44c(),
            ]);
            abi_call2!(CHR_ANM_RESULT_SET_TRANSLATE, node, saved.as_mut_ptr() as u32);
        }
        let mut rotation = crate::platform::GuestLocal::new( [0.0f32; 3]);
        abi_call2!(CHR_ANM_RESULT_GET_ROTATE_DEG, node, rotation.as_mut_ptr() as u32);
        rotation[0] -= platform::read_f32(crate::platform::rel(0x807C_F87C));
        abi_call2!(CHR_ANM_RESULT_SET_ROTATE_DEG, node, rotation.as_mut_ptr() as u32);
    }
}

/// Runs the switch's opening states `0`..`7` and the shared `0x10` exit.
///
/// # Original
/// - Ghidra: `FUN_807839D0` at `0x807839D0` (756 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807839d0_FUN_807839d0.c`
///
/// # Arguments
/// - `actor`: the switch object; state word `+0x450`, countdown `+0x43C`,
///   angle step `+0x438`, model `+0x430` and `+0x434`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances the state word and, per state, waits one frame, rotates the panel
/// by `0x807CF874`, re-arms the `+0x434` curve, emits cue `0x60` through
/// `0x80105240`, plays the clip and spawns the `0x800F69F0` effect record.
///
/// # Safety
/// `actor` must be live with the model at `+0x430` and the curve at `+0x434`.
///
/// # Confidence
/// medium - every branch, store and pool address is literal; the two
/// 0x801037C0/0x801680E0 helper families are identified only by address.
pub unsafe fn run_switch_opening_states_807839d0(actor: usize) {
    let teresa = DaWmTeresa::at(actor);
    let body = DBaseActor::at(actor);
    match teresa.unk_450() {
        0 => teresa.set_unk_450(1),
        1 => {
            // lha (0x80783A2C): a halfword, sign-extended.
            let divisor = platform::read_u16(crate::platform::rel(0x8081_87C4)) as i16 as i32;
            teresa.set_unk_438(-((body.angle().y() as i32) / divisor));
            teresa.set_unk_43c(divisor);
            teresa.set_unk_450(2);
        }
        2 => {
            if teresa.unk_43c() < 1 {
                body.angle().set_y(0);
                teresa.set_unk_43c(platform::read_u16(crate::platform::rel(0x8081_87C8)) as i16 as i32);
                teresa.set_unk_450(3);
            } else {
                teresa.set_unk_43c(teresa.unk_43c() - 1);
                body.angle().set_y(((body.angle().y() as u16)
                        .wrapping_add((teresa.unk_438() as u32) as u16)) as i16);
            }
        }
        3 => {
            if teresa.unk_43c() < 1 {
                teresa.set_unk_450(4);
            } else {
                teresa.set_unk_43c(teresa.unk_43c() - 1);
            }
        }
        4 => {
            teresa.set_unk_428((1) as i32);
            call_f32_u32(
                BANM_SET_RATE,
                platform::read_f32(crate::platform::rel(0x807C_F874)),
                (actor + 0x2A8) as u32,
            );
            call_f32_u32(
                FANM_SET_FRAME,
                platform::read_f32(crate::platform::rel(0x807C_F830)),
                (actor + 0x2A8) as u32,
            );
            call_f32_u32(
                BANM_SET_RATE,
                platform::read_f32(crate::platform::rel(0x807C_F830)),
                (actor + 0x270) as u32,
            );
            RecRunSwitchOpeningStatesPtrAtActor0x434::at(ptr_at(actor + 0x434)).set_unk_3c(crate::platform::rel(0x8081_87F8));
            call_f32_u32x3(
                0x8010_38F0,
                platform::read_f32(crate::platform::rel(0x807C_F830)),
                teresa.unk_434(),
                0,
                0xFFFF_FFFF,
            );
            teresa.set_unk_43c(platform::read_u16(crate::platform::rel(0x8081_87CA)) as i16 as i32);
            abi_call4!(
                D_WM_SE_MANAGER_PLAY_SOUND,
                platform::read_u32(0x8042_A27C),
                0x60,
                body.pos().addr,
                1
            );
            teresa.set_unk_450(5);
        }
        5 => {
            if teresa.unk_43c() < 1 {
                teresa.set_unk_450(6);
            } else {
                abi_call1!(0x8010_37C0, teresa.unk_434());
                vmethod0(actor + 0x1F0, 0x1C);
                teresa.set_unk_43c(teresa.unk_43c() - 1);
            }
        }
        6 => {
            let model = teresa.unk_430() as usize;
    let model_obj = WmTeresaUnk430::at(model);
            // f1 = model x - actor x, f2 = model z - actor z (0x80783B88..0x80783BD4).
            let atan2s = crate::platform::guest_fn!(0x8016_11C0, fn(f32, f32) -> u32);
            let angle = atan2s(
                model_obj.unk_ac() - body.pos().x(),
                model_obj.unk_b4() - body.pos().z(),
            ) as i16;
            teresa.set_unk_438(angle as i32 / platform::read_u16(crate::platform::rel(0x8081_87C4)) as i16 as i32);
            teresa.set_unk_43c(platform::read_u16(crate::platform::rel(0x8081_87C4)) as i16 as i32);
            // observed: +0x430 and the target position are loaded after the angle
            // call (0x80783BF0, 0x80783C20..0x80783C2C).
            let target = WmTeresaUnk430::at(teresa.unk_430() as usize);
            let mut offset = crate::platform::GuestLocal::new([
                target.unk_ac(),
                target.unk_b0(),
                target.unk_b4(),
            ]);
            call_f32x3_u32x5(
                0x800F_69F0,
                platform::read_f32(crate::platform::rel(0x8081_87D4)),
                platform::read_f32(crate::platform::rel(0x8081_87DC)) * platform::read_f32(crate::platform::rel(0x8081_87A8)),
                platform::read_f32(crate::platform::rel(0x8081_87E0)) * platform::read_f32(crate::platform::rel(0x8081_87A8)),
                actor as u32,
                offset.as_mut_ptr() as u32,
                0,
                platform::read_u16(crate::platform::rel(0x8081_87D8)) as i16 as i32 as u32,
                0x8037_7DE0,
            );
            teresa.set_unk_450(7);
        }
        7 => {
            if teresa.unk_43c() > 0 {
                teresa.set_unk_43c(teresa.unk_43c() - 1);
                body.angle().set_y(((body.angle().y() as u16)
                        .wrapping_add((teresa.unk_438() as u32) as u16)) as i16);
            }
            if abi_call1!(D_WM_DEMO_ACTOR_PROC_DEMO_JUMP_BASE, actor) != 0 {
                teresa.set_unk_450(0x10);
            }
        }
        0x10 => {
            actor_method0(actor, 0x68);
        }
        _ => {}
    }
}

/// Runs the switch's closing states `8`..`0x10`.
///
/// # Original
/// - Ghidra: `FUN_80783CE0` at `0x80783CE0` (748 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80783ce0_FUN_80783ce0.c`
///
/// # Arguments
/// - `actor`: the switch object; state `+0x450`, countdown `+0x43C`, angle
///   step `+0x438`, model `+0x434` and effect host `+0x2A8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts the closing clip, emits cue `0x61`, restores the panel through
/// `0x800F6AB0`/`0x800F6CB0`, then waits the `0x808187C6` countdown while
/// stepping the angle, and finally runs [`call_807837f0_and_set_unk_424_80783540`] and the `+0x60`
/// virtual exit.
///
/// # Safety
/// `actor` must be live and the model at `+0x434` allocated.
///
/// # Confidence
/// medium - the state machine is literal; the range call at state `0x0E` is
/// printed with two `(double)` casts and reconstructed as two `f32` arguments.
pub unsafe fn run_switch_closing_states_80783ce0(actor: usize) {
    let teresa = DaWmTeresa::at(actor);
    let body = DBaseActor::at(actor);
    match teresa.unk_450() {
        8 => {
            teresa.set_unk_450(9);
            body.set_draw_enabled(true);
        }
        9 => {
            let mut point = crate::platform::GuestLocal::new( [0.0f32; 3]);
            read_switch_model_position_80783890(point.as_mut_ptr(), actor);
            call_f32x3_u32x5(
                0x800F_69F0,
                platform::read_f32(crate::platform::rel(0x8081_87E8)),
                platform::read_f32(crate::platform::rel(0x8081_87F0)) * platform::read_f32(crate::platform::rel(0x8081_87A8)),
                platform::read_f32(crate::platform::rel(0x8081_87F4)) * platform::read_f32(crate::platform::rel(0x8081_87A8)),
                actor as u32,
                point.as_mut_ptr() as u32,
                0,
                platform::read_u16(crate::platform::rel(0x8081_87EC)) as i16 as i32 as u32,
                0x8037_7DE0,
            );
            teresa.set_unk_450(10);
        }
        10 => {
            if abi_call1!(D_WM_DEMO_ACTOR_PROC_DEMO_JUMP_BASE, actor) != 0 {
                abi_call1!(0x800F_6CB0, actor);
                teresa.set_unk_43c(platform::read_u16(crate::platform::rel(0x8081_87C8)) as i16 as i32);
                teresa.set_unk_450(0x0B);
            }
        }
        0x0B => {
            if teresa.unk_43c() < 1 {
                teresa.set_unk_450(0x0C);
            } else {
                teresa.set_unk_43c(teresa.unk_43c() - 1);
            }
        }
        0x0C => {
            teresa.set_unk_428((1) as i32);
            call_f32_u32(
                BANM_SET_RATE,
                platform::read_f32(crate::platform::rel(0x807C_F874)),
                (actor + 0x2A8) as u32,
            );
            call_f32_u32(
                FANM_SET_FRAME,
                platform::read_f32(crate::platform::rel(0x807C_F830)),
                (actor + 0x2A8) as u32,
            );
            call_f32_u32(
                BANM_SET_RATE,
                platform::read_f32(crate::platform::rel(0x807C_F830)),
                (actor + 0x270) as u32,
            );
            RecRunSwitchClosingStatesPtrAtActor0x434::at(ptr_at(actor + 0x434)).set_unk_3c(crate::platform::rel(0x8081_87F8));
            call_f32_u32x3(
                0x8010_38F0,
                platform::read_f32(crate::platform::rel(0x807C_F830)),
                teresa.unk_434(),
                0,
                0xFFFF_FFFF,
            );
            teresa.set_unk_43c(platform::read_u16(crate::platform::rel(0x8081_87CA)) as i16 as i32);
            abi_call4!(
                D_WM_SE_MANAGER_PLAY_SOUND,
                platform::read_u32(0x8042_A27C),
                0x61,
                body.pos().addr,
                1
            );
            teresa.set_unk_450(0x0D);
        }
        0x0D => {
            if teresa.unk_43c() < 1 {
                teresa.set_unk_450(0x0E);
            } else {
                abi_call1!(0x8010_37C0, teresa.unk_434());
                vmethod0(actor + 0x2A8, 0x14);
                teresa.set_unk_43c(teresa.unk_43c() - 1);
            }
        }
        0x0E => {
            teresa.set_unk_428((0) as i32);
            call_f32_u32(
                BANM_SET_RATE,
                platform::read_f32(crate::platform::rel(0x807C_F874)),
                (actor + 0x270) as u32,
            );
            let angle = call_f32x2(
                C_M_ATAN2S,
                -platform::read_f32(0x8037_7DD4),
                -platform::read_f32(0x8037_7DDC),
            ) as i16;
            teresa.set_unk_438(angle as i32 / platform::read_u16(crate::platform::rel(0x8081_87C6)) as i16 as i32);
            teresa.set_unk_43c(platform::read_u16(crate::platform::rel(0x8081_87C6)) as i16 as i32);
            teresa.set_unk_450(0x0F);
        }
        0x0F => {
            if teresa.unk_43c() < 1 {
                let angle = call_f32x2(
                    C_M_ATAN2S,
                    -platform::read_f32(0x8037_7DD4),
                    -platform::read_f32(0x8037_7DDC),
                );
                body.angle().set_y((angle) as i16);
                teresa.set_unk_450(0x10);
            } else {
                teresa.set_unk_43c(teresa.unk_43c() - 1);
                body.angle().set_y(((body.angle().y() as u16)
                        .wrapping_add((teresa.unk_438() as u32) as u16)) as i16);
            }
        }
        0x10 => {
            crate::platform::in_frame(crate::platform::rel(0x8078_3540u32), || call_807837f0_and_set_unk_424_80783540(actor));
            actor_method0(actor, 0x68);
        }
        _ => {}
    }
}

/// Model and animation loader of the bases-side `teresa` actor.
///
/// Mounts `g3d/teresa.brres`, builds three `0x40`-byte model panes
/// (`teresaA`, `teresaA_otherA`, `teresaB`, priority `0x12B`), creates up to
/// three animation objects per pane (`wait`, `wait_otherA1`, `shay_teresaB`),
/// attaches them to the panes, seeds the frame state and parents the model
/// block.
///
/// # Original
/// - Ghidra: `FUN_80782f60` at `0x80782F60` (836 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80782f60_FUN_80782f60.c`
///
/// # Arguments
/// * `this` - `teresa` actor; layout `+0x190`, archive `+0x1AC`, panes `+0x1B0`,
///   second model `+0x1F0`, chr anims `+0x270`, clr anims `+0x318`, tex anims
///   `+0x39C`, second animator `+0x3F4`, frame `+0x308`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Mounts the archive, creates the panes/animations, writes the three `+0x2A4`
/// index bytes and the frame state, and parents both model blocks.
///
/// # Safety
/// `this` must be a live actor; `G_RES_MNG`/`G_GAME_HEAP` and the name tables at
/// `0x808188xx` must be mapped.
///
/// # Confidence
/// high - every pane/animation name, priority, stride and index table is read out
/// of the image; the `0x80166F60 -> 0x80166EF0(f1 - 1.0)` frame seed is literal.
pub unsafe fn da_wm_teresa_create_model(this: usize) {
    let teresa = DaWmTeresa::at(this);
    // observed: the `_savegpr_19` thunk at 0x802DCD54 preserves `r3`, so `this`
    // is the incoming receiver even though the export lost it.
    let pane_names: [usize; 3] = [crate::platform::rel(STR_TERESAA), crate::platform::rel(STR_TERESA_OTHERA), crate::platform::rel(STR_TERESAB)];
    let anim_names: [usize; 3] = [crate::platform::rel(STR_WAIT), crate::platform::rel(STR_WAIT_OTHERA1), crate::platform::rel(STR_SHAY_TERESAB)];

    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        this + 0x190,
        0xFFFF_FFFFu32,
        platform::read_u32(G_GAME_HEAP),
        0u32,
        0x20u32
    );
    let archive = abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(STR_TERESA), // "teresa"
        crate::platform::rel(STR_G3D_TERESA_BRRES)  // "g3d/teresa.brres"
    );
    teresa.set_unk_1ac(archive);

    for i in 0..3usize {
        let pane = crate::platform::GuestLocal::new( abi_call2!(RES_FILE_GET_RES_MDL, this + 0x1AC, pane_names[i] as u32));
        let pane_ptr = (pane.as_ptr() as *const u32) as u32;
        abi_call6!(
            MDL_CREATE,
            this + 0x1B0 + i * 0x40,
            pane_ptr,
            this + 0x190,
            0x12Bu32,
            1u32,
            0u32
        );
        abi_call1!(0x800F_2A30, this + 0x1B0 + i * 0x40);
    }

    for i in 0..3usize {
        let name = anim_names[i] as u32;
        let pane = crate::platform::GuestLocal::new( abi_call2!(RES_FILE_GET_RES_MDL, this + 0x1AC, pane_names[i] as u32));
        let pane_ptr = (pane.as_ptr() as *const u32) as u32;
        // observed: `[0x807CF85C + i*4]` is zero for i = 0..2 in the image.
        let index = platform::read_u32(crate::platform::rel(TBL_807CF85C) + i * 4);

        let chr = abi_call2!(RES_FILE_GET_RES_ANM_CHR, this + 0x1AC, name);
        if chr != 0 {
            let anim = crate::platform::GuestLocal::new( chr);
            let anim_ptr = (anim.as_ptr() as *const u32) as u32;
            abi_call5!(
                ANM_CHR_CREATE,
                this + 0x270 + i * 0x38,
                pane_ptr,
                anim_ptr,
                this + 0x190,
                0u32
            );
            WmByteCell::at(this + DaWmTeresa::OFFSET_UNK_2A4 + i * 0x38).set_value(index as u8);
            call_f32_u32(BANM_SET_RATE, 1.0, (this + 0x270 + i * 0x38) as u32);
        }

        let clr = abi_call2!(RES_FILE_GET_RES_ANM_CLR, this + 0x1AC, name);
        if clr != 0 {
            let anim = crate::platform::GuestLocal::new( clr);
            let anim_ptr = (anim.as_ptr() as *const u32) as u32;
            abi_call6!(
                ANM_MAT_CLR_CREATE,
                this + 0x318 + i * 0x2C,
                pane_ptr,
                anim_ptr,
                this + 0x190,
                0u32,
                1u32
            );
            abi_call3!(ANM_MAT_CLR_SET_PLAY_MODE, this + 0x318 + i * 0x2C, index, 0u32);
            call_f32_u32x2(ANM_MAT_CLR_SET_RATE, 1.0, (this + 0x318 + i * 0x2C) as u32, 0);
        }

        let tex = abi_call2!(RES_FILE_GET_RES_ANM_TEX_PAT, this + 0x1AC, name);
        if tex != 0 {
            let anim = crate::platform::GuestLocal::new( tex);
            let anim_ptr = (anim.as_ptr() as *const u32) as u32;
            abi_call6!(
                ANM_TEX_PAT_CREATE,
                this + 0x39C + i * 0x2C,
                pane_ptr,
                anim_ptr,
                this + 0x190,
                0u32,
                1u32
            );
            abi_call3!(ANM_TEX_PAT_SET_PLAY_MODE, this + 0x39C + i * 0x2C, index, 0u32);
            call_f32_u32x2(ANM_TEX_PAT_SET_RATE, 1.0, (this + 0x39C + i * 0x2C) as u32, 0);
        }
    }

    for i in 0..3usize {
        let name = anim_names[i] as u32;
        let pane = this + 0x1B0 + i * 0x40;
        // observed: `[0x807CF868 + i*4]` is zero for i = 0..2.
        let index = platform::read_u32(crate::platform::rel(TBL_807CF868) + i * 4) as usize;

        if abi_call2!(RES_FILE_GET_RES_ANM_CLR, this + 0x1AC, name) != 0 {
            call_f32_u32x2(
                MDL_SET_ANM,
                0.0,
                pane as u32,
                (this + index * 0x2C + 0x318) as u32,
            );
        }
        if abi_call2!(RES_FILE_GET_RES_ANM_CHR, this + 0x1AC, name) != 0 {
            call_f32_u32x2(
                MDL_SET_ANM,
                0.0,
                pane as u32,
                (this + index * 0x38 + 0x270) as u32,
            );
        }
        if abi_call2!(RES_FILE_GET_RES_ANM_TEX_PAT, this + 0x1AC, name) != 0 {
            call_f32_u32x2(
                MDL_SET_ANM,
                0.0,
                pane as u32,
                (this + index * 0x2C + 0x39C) as u32,
            );
        }
    }

    call_f32_u32(
        FANM_SET_FRAME,
        teresa.unk_308() - 1.0,
        (this + 0x2E0) as u32,
    );
    call_f32_u32(BANM_SET_RATE, 0.0, (this + 0x2E0) as u32);

    let frame = crate::platform::guest_fn!(0x8016_6F60, fn(u32, u32) -> f32)((this + 0x3F4) as u32, 0);
    call_f32_u32x2(ANM_TEX_PAT_SET_FRAME, frame - 1.0, (this + 0x3F4) as u32, 0);
    call_f32_u32x2(ANM_TEX_PAT_SET_RATE, 0.0, (this + 0x3F4) as u32, 0);

    abi_call2!(MDL_SET_CALLBACK, this + 0x1F0, this + 0x188);
    abi_call2!(MDL_SET_CALLBACK, this + 0x1B0, this + 0x188);
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, this + 0x190);
}

/// Sets `+0x424 = 2` and replays `+0x434` through `0x801038F0`.
///
/// # Original
/// - Ghidra: `FUN_80783590` at `0x80783590` (32 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80783590_FUN_80783590.c`
///
/// # Arguments
/// * `this` - object with the state at `+0x424` and the sound at `+0x434`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// Writes `+0x424 = 2`, then tail-calls
/// `0x801038F0(0.0, *(this + 0x434), 0, 0xFFFFFFFF)`.
///
/// # Safety
/// The `+0x434` handle must be live.
///
/// # Confidence
/// high - the literal `2`, the `0.0` load at `0x807CF830` and the tail branch
/// are literal.
pub unsafe fn replay_switch_clip_80783590(this: usize) -> u32 {
    let teresa = DaWmTeresa::at(this);
    teresa.set_unk_424(2);
    call_f32_u32x3(
        0x8010_38F0,
        platform::read_f32(crate::platform::rel(0x807C_F830)),
        teresa.unk_434(),
        0,
        0xFFFF_FFFF,
    )
}

/// Dispatches virtual slot `+0x14` on whichever of the three sub-objects is selected.
///
/// # Original
/// - Ghidra: `FUN_80782ed0` at `0x80782ED0` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80782ed0_FUN_80782ed0.c`
///
/// # Arguments
/// * `this` - object with the mode word at `+0x428`.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Mode `0` calls slot `+0x14` of `+0x1B0`, mode `1` of `+0x1F0`, mode `2` of
/// `+0x230`; any other value does nothing.
///
/// # Safety
/// The selected sub-object must hold a live vtable at its own address.
///
/// # Confidence
/// high - three `lwzu r12,off(r3)` / `lwz r12,0x14(r12)` / `bctr` triples with
/// explicit mode compares; the `lwzu` makes the receiver `this+off`.
pub unsafe fn dispatch_selected_sub_object_80782ed0(this: usize) -> u32 {
    let teresa = DaWmTeresa::at(this);
    match teresa.unk_428() {
        0 => {
            vmethod0(this + 0x1B0, 0x14);
        }
        1 => {
            vmethod0(this + 0x1F0, 0x14);
        }
        2 => {
            vmethod0(this + 0x230, 0x14);
        }
        _ => {}
    }
    1
}

/// Splits the radius-130 circumference into `count` equal steps.
///
/// # Original
/// - Ghidra: `FUN_80783930` at `0x80783930` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80783930_FUN_80783930.c`
///
/// # Arguments
/// * `_unused` - never read (the `r3` slot survives from the caller).
/// * `count` - unsigned step count used as the divisor.
///
/// # Returns
/// `(f32)(3.1415926 * (2.0f * 130.0f) / count)` = `2π·130 / count`, widened back
/// to `f64` by the closing `frsp` only (no `fcfid`), so the value is single
/// precision.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the body only touches REL constants.
///
/// # Confidence
/// high - `0x807CF888` is the double `3.1415926`, `0x807CF890` the float `2.0`,
/// `0x808187C0` the float `130.0` and `0x807CF898` the `2^52 + 2^31` magic; the
/// `xoris`/`0x4330` ladder is the unsigned-int-to-double conversion.
pub unsafe fn compute_circumference_step_80783930(_unused: u32, count: u32) -> f64 {
    // observed: `xoris r3,r4,0x8000` plus the `0x43300000` pair and the
    // subtrahend at 0x807C_F898 convert `count` as an unsigned 32-bit value.
    let converted = f64::from_bits(0x4330_0000_0000_0000 | (count as u64 ^ 0x8000_0000))
        - read_f64(crate::platform::rel(0x807C_F898));
    let circumference = read_f64(crate::platform::rel(0x807C_F888))
        * (platform::read_f32(crate::platform::rel(0x807C_F890)) * platform::read_f32(crate::platform::rel(0x8081_87C0))) as f64;
    (circumference / converted) as f32 as f64
}

/// Initialises the `cobHatenaSwitch` swing radius, step and pivot position.
///
/// # Original
/// - Ghidra: `FUN_807837f0` at `0x807837F0` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807837f0_FUN_807837f0.c`
///
/// # Arguments
/// * `this` - `cobHatenaSwitch` object with direction `+0xDC`, radius
///   `+0x10C`, angle step `+0x42C`, position `+0xAC..+0xB4` and the `+0x430`
///   model handle.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Points the direction at `-X` (`[-1.0, 0.0, 0.0]`) through `0x800F6410`,
/// stores the `2π·130 / 300` radius from [`compute_circumference_step_80783930`] at `+0x10C`, stores
/// `0x10000 / 300` at `+0x42C` and copies the [`read_switch_model_position_80783890`] pivot into
/// `+0xAC..+0xB4`.
///
/// # Safety
/// `this` must be live, its `+0x430` model loaded and `+0xDC` writable.
///
/// # Confidence
/// high - the constants `0x807CF880` = `-1.0`, `0x807CF830` = `0.0` and the
/// signed halfword `0x808187B8` = `300` are all read from the REL; `divw`
/// truncates the `0x10000 / 300` step.
pub unsafe fn init_orbit_speed_and_position_807837f0(this: usize) {
    let teresa = DaWmTeresa::at(this);
    let body = DBaseActor::at(this);
    let direction = crate::platform::GuestLocal::new( [
        platform::read_f32(crate::platform::rel(0x807C_F880)),
        platform::read_f32(crate::platform::rel(0x807C_F830)),
        platform::read_f32(crate::platform::rel(0x807C_F830)),
    ]);
    abi_call2!(0x800F_6410, this, direction.as_ptr() as u32);

    // observed: the divisor is the signed halfword at 0x808187B8 (300), used
    // both by the radius helper and by the `divw` step below.
    let sample_count = platform::read_u16(crate::platform::rel(0x8081_87B8)) as i16 as u32;
    let radius = compute_circumference_step_80783930(this as u32, sample_count) as f32;
    body.set_forward_speed(radius);
    teresa.set_unk_42c((0x1_0000u32 / sample_count) as u16);

    let mut position = crate::platform::GuestLocal::new( [0.0f32; 3]);
    read_switch_model_position_80783890(position.as_mut_ptr(), this);
    body.pos().set_x(position[0]);
    body.pos().set_y(position[1]);
    body.pos().set_z(position[2]);
}

/// Rebuilds the three `+0x1B0` matrices from the position and source angles.
///
/// # Original
/// - Ghidra: `FUN_80783300` at `0x80783300` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80783300_FUN_80783300.c`
///
/// # Arguments
/// * `this` - `cobHatenaSwitch` object; position `+0xAC..+0xB4`, angles
///   `+0x100..+0x104`, source pointer `+0x434`, gate byte `+0x440`, three
///   adapters at `+0x1B0` stride `0x40`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each of three adapters: clears/sets `+0x440` around the first pass,
/// builds the matrix at `+0x7C` with the position (its `y` receives the source
/// pointer's `+0xC` float), applies the three halfword angles through
/// `0x8016EF50`, then copies the matrix and colour into the adapter and runs
/// `0x8016A1A0(adapter, 0)`.
///
/// # Safety
/// `this` must be a live `cobHatenaSwitch` and `+0x434` must point to a live
/// object.
///
/// # Confidence
/// medium - the loop, offsets and all four calls are literal; `0x801C0BD0`'s
/// three float operands are the stack words Ghidra leaves out of the call
/// (same shape as `da_wm_switch_calc_model`), and `+0x434` supplies the `y` bias.
pub unsafe fn da_wm_teresa_calc_model(this: usize) {
    let teresa = DaWmTeresa::at(this);
    let body = DBaseActor::at(this);
    for i in 0..3usize {
        if i == 0 {
            teresa.set_unk_440(0);
        }
        let source = teresa.unk_434() as usize;
    let source_obj = WmTeresaUnk434::at(source);
        let x = body.pos().x();
        let y = body.pos().y() + source_obj.unk_c();
        let z = body.pos().z();
        let mut angle_x = crate::platform::GuestLocal::new(body.angle().x() as u16);
        let mut angle_y = crate::platform::GuestLocal::new(body.angle().y() as u16);
        let mut angle_z = crate::platform::GuestLocal::new(body.angle().z() as u16);
        call_f32x3_u32(PSMTX_TRANS, x, y, z, body.matrix_addr());
        abi_call4!(
            M_MTX_ZX_YROT_M,
            body.matrix_addr(),
            (angle_x.as_mut_ptr() as *mut u16) as u32,
            (angle_y.as_mut_ptr() as *mut u16) as u32,
            (angle_z.as_mut_ptr() as *mut u16) as u32
        );
        let adapter = this + 0x1B0 + i * 0x40;
        abi_call2!(SCN_LEAF_SET_LOCAL_MTX, adapter, body.matrix_addr());
        abi_call2!(SCN_LEAF_SET_SCALE, adapter, body.scale().addr);
        abi_call2!(SCN_LEAF_CALC, adapter, 0);
        if i == 0 {
            teresa.set_unk_440(1);
        }
    }
}

/// Tears down the route node object and optionally frees it.
///
/// Rebinds the `+0x60` vtable, releases the `+0x434` child through its slot
/// `+0x8`, destroys the four embedded element arrays, resets the three
/// transform chains and the base object, and frees when `free > 0`.
///
/// # Original
/// - Ghidra: `FUN_80782C40` at `0x8078_2C40` (284 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80782c40_FUN_80782c40.c`
/// - Raw words: `lis r4,0x8082` + `addi r4,r4,-30456` writes the vtable
///   `0x80818908` to `+0x60`; `lwz r12,0x0(r3)` + `lwz r12,0x8(r12)` +
///   `bcctr` is the child's slot `+0x8`; the four `bl 0x802DCA98` calls use
///   element sizes/counts `0x2C/3`, `0x2C/3`, `0x38/3`, `0x40/3`;
///   `4081000C` is the `free > 0` guard around `0x80162920`.
///
/// # Arguments
/// * `this` - route node object, or zero.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls the child virtual, four `0x802DCA98` array destructors,
/// `0x80069060`, `0x8016A340`, `0x8016A780`, `0x800F2770` and optionally
/// `0x80162920`.
///
/// # Safety
/// `this` must be null or a live object of this layout.
///
/// # Confidence
/// high - the vtable constant, the slot offset, all four array descriptors and
/// the free guard are literal.
pub unsafe fn da_wm_teresa_dtor(this: usize, free: i32) -> usize {
    let teresa = DaWmTeresa::at(this);
    let demo = DWmDemoActor::at(this);
    if this != 0 {
        let child = teresa.unk_434() as usize;
        platform::write_u32(this + DaWmTeresa::OFFSET_VPTR, crate::platform::rel(0x8081_8908));

        if child != 0 {
            let vtable = platform::read_u32(child) as usize;
            let slot = platform::read_u32(vtable + 8) as usize;
            abi_call2!(slot, child, 1);
        }

        abi_call4!(0x802D_CA98, this + 0x39C, 0x8016_6A70, 0x2C, 3);
        abi_call4!(0x802D_CA98, this + 0x318, 0x8016_5E70, 0x2C, 3);
        abi_call4!(0x802D_CA98, this + 0x270, crate::platform::rel(0x8064_B270u32), 0x38, 3);
        abi_call4!(0x802D_CA98, this + 0x1B0, 0x8016_9D20, 0x40, 3);
        abi_call2!(D_HEAP_ALLOCATOR_DT, this + 0x190, 0xFFFF_FFFF);
        abi_call2!(SMDL_DT, demo.model_smdl_addr(), 0xFFFF_FFFF);
        abi_call2!(M_HEAP_ALLOCATOR_DT, demo.heap_view_addr(), 0xFFFF_FFFF);
        abi_call2!(D_WM_ACTOR_DT, this, 0);

        if free > 0 {
            abi_call1!(F_BASE_DL, this);
        }
    }

    this
}
