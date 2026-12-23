//! daEnOnewayGate_c: the one-way gate world enemy (unit oneway_gate; the archive is g3d/ben.brres, model "ben"). Its file holds 16 functions.
//! States: CloseWait, Open, OpenWait and Close, registered by register_oneway_gate_states; the step functions are da_en_oneway_gate_execute_state_open, _open_wait and _close.
//! Open and Close sweep angle_swing towards a per-side limit and set the z angle from angle_base; OpenWait switches to Close when no player is in the box (oneway_gate_is_box_clear_of_players_80ad98b0).
//! Three contact callbacks (oneway_gate_contact_open_if_dir2_side1_or_dir3_side0_80ad9580, oneway_gate_contact_open_if_dir2_side0_or_dir3_side1_80ad9660, oneway_gate_contact_open_if_x_order_80ad9740) move a CloseWait gate to Open, depending on direction, facing side and the contacting actor's position.
//! Start at da_en_oneway_gate_c_class_init (the constructor) and oneway_gate_load_ben_model_80ad9130 (the model); oneway_gate_install_bg_ctr_with_contact_callbacks_80ad9470 installs the contact animator.

#![allow(unused_imports)]

use crate::game::layouts::{Tbl80B5DE20, Tbl80B76940, Tbl80B76968, Tbl80B76990, Tbl80B769B8, Tbl80B76A00};
use crate::game::enemies::*;
use crate::game::layouts::{DActor, DaEnOnewayGate};
use crate::game::layouts::{DBaseActor, DEn, OnewayGatePlayer};

/// `dBg_ctr_c::set( dActor_c*, float, float, float, float, void (*)( dActor_c*, dActor_c* ), void (*)( dActor_c*, dActor_c* ), void (*)( dActor_c*, dActor_c*, unsigned char ), unsigned char, unsigned char, mVec3_c* )`.
const D_BG_CTR_SET_8007FA40: usize = 0x8007_FA40;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const STATE_OPEN_WAIT: u32 = EN80_NAME_80B768C8;
const STATE_CLOSE: u32 = EN80_NAME_80B76908;
const STATE_CLOSE_WAIT: u32 = EN80_NAME_80B76848;
const STATE_CLOSE_WAIT_2: u32 = 0x80B7_6848;
const STR_DA_EN_ONEWAY_GATE_C_STATE_ID_CLOSE_WAIT: u32 = 0x80B5_E150;
const STATE_OPEN: u32 = 0x80B7_6888;
const STR_DA_EN_ONEWAY_GATE_C_STATE_ID_OPEN: u32 = 0x80B5_E174;
const STATE_OPEN_WAIT_2: u32 = 0x80B7_68C8;
const STR_DA_EN_ONEWAY_GATE_C_STATE_ID_OPEN_WAIT: u32 = 0x80B5_E194;
const STATE_CLOSE_2: u32 = 0x80B7_6908;
const STR_DA_EN_ONEWAY_GATE_C_STATE_ID_CLOSE: u32 = 0x80B5_E1B8;
const STR_BEN: u32 = EN80_STR_80B5DE38;
const STR_G3D_BEN_BRRES: u32 = EN80_STR_80B5DE28;
const F_0: usize = EN80_DAT_80B30A08;
const F_NEG_16: usize = EN80_DAT_80B30A0C;
const F_16: usize = EN80_DAT_80B30A10;
const F_NEG_8: usize = EN80_DAT_80B30A20;
const F_40: usize = EN80_DAT_80B30A24;
const F_NEG_40: usize = EN80_DAT_80B30A28;
const F_8: usize = EN80_DAT_80B30A2C;
const F_NEG_32: usize = EN80_DAT_80B30A30;
const F_32: usize = EN80_DAT_80B30A34;
const STATE_OPEN_2: u32 = EN80_NAME_80B76888;
const F_8_2: usize = 0x80B3_0A2C;


/// Opening sweep. Steps angle_swing by the per-side step and clamps it at the per-side limit once
/// its magnitude reaches the limit; the z angle is set to angle_base plus angle_swing. When the
/// clamp is reached the gate switches to OpenWait.
///
/// # Original
/// - Ghidra: `FUN_80ad9b70` at `0x80AD9B70` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad9b70_FUN_80ad9b70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - ben actor; side `+0x348`, angle words `+0x554`/`+0x556`,
///   facing `+0x104`.
///
/// # Side effects
/// Writes `+0x556`, `+0x104` and may change state.
///
/// # Safety
/// The class vtable must be readable and the side byte `0` or `1`.
///
/// # Confidence
/// high - the table values were read from the image and both comparisons are
/// literal.
pub unsafe fn da_en_oneway_gate_execute_state_open(this: usize) {
    let gate = DaEnOnewayGate::at(this);
    let index = crate::game::layouts::DActor::at(this as usize).facing() as usize * 2;
    let limit = read_i16(rel(EN80_DAT_80B30A3C) + index);
    let step = read_i16(rel(EN80_DAT_80B30A38) + index);

    let stepped = ((gate.angle_swing() as u16) as i16).wrapping_add(step);
    gate.set_angle_swing((stepped as u16) as i16);

    let limit_abs = call1(ABS, limit as i32 as u32) as i32;
    let stepped_abs = call1(ABS, ((gate.angle_swing() as u16) as i16) as i32 as u32) as i32;
    if limit_abs <= stepped_abs {
        gate.set_angle_swing((limit as u16) as i16);
    }

    let total = gate.angle_base().wrapping_add((gate.angle_swing() as u16) as i16);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((total as u16) as i16);

    if limit_abs <= stepped_abs {
        call2(
            vmethod(this, 0x60, 0xD4),
            this as u32,
            rel(STATE_OPEN_WAIT),
        );
    }
}

/// Waits for the gate to stay open. While the base timer_0 is non-zero it does nothing; once it is
/// zero and no player overlaps the gate box, the gate switches to Close.
///
/// # Original
/// - Ghidra: `FUN_80ad9c80` at `0x80AD9C80` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad9c80_FUN_80ad9c80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - ben actor; gate word `+0x500`.
///
/// # Side effects
/// May change the actor state.
///
/// # Safety
/// The class vtable must be readable; `0x80AD98B0` is called by address.
///
/// # Confidence
/// medium - the guard and the state key are literal; the callee is a
/// not-translated helper whose GQR-noise export prevents a faithful body.
pub unsafe fn da_en_oneway_gate_execute_state_open_wait(this: usize) {
    let en = DEn::at(this);
    if (en.timer_0() as i16) != 0 {
        return;
    }
    if call1(rel(EN80_FN_80AD98B0), this as u32) == 0 {
        return;
    }
    call2(
        vmethod(this, 0x60, 0xD4),
        this as u32,
        rel(STATE_CLOSE),
    );
}

/// Closing sweep, the mirror of the open sweep with its own per-side tables. It steps angle_swing
/// towards the closed limit, sets the z angle from angle_base and angle_swing, and switches to
/// CloseWait when the clamp is reached.
///
/// # Original
/// - Ghidra: `FUN_80ad9d10` at `0x80AD9D10` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad9d10_FUN_80ad9d10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - ben actor; side `+0x348`, angle words `+0x554`/`+0x556`,
///   facing `+0x104`.
///
/// # Side effects
/// Writes `+0x556`, `+0x104` and may change state.
///
/// # Safety
/// The class vtable must be readable and the side byte `0` or `1`.
///
/// # Confidence
/// high - the mirrored table values were read from the image and the state key
/// is literal.
pub unsafe fn da_en_oneway_gate_execute_state_close(this: usize) {
    let gate = DaEnOnewayGate::at(this);
    let index = crate::game::layouts::DActor::at(this as usize).facing() as usize * 2;
    let limit = read_i16(rel(EN80_DAT_80B30A44) + index);
    let step = read_i16(rel(EN80_DAT_80B30A40) + index);

    let stepped = ((gate.angle_swing() as u16) as i16).wrapping_add(step);
    gate.set_angle_swing((stepped as u16) as i16);

    let limit_abs = call1(ABS, limit as i32 as u32) as i32;
    let stepped_abs = call1(ABS, ((gate.angle_swing() as u16) as i16) as i32 as u32) as i32;
    if limit_abs <= stepped_abs {
        gate.set_angle_swing((limit as u16) as i16);
    }

    let total = gate.angle_base().wrapping_add((gate.angle_swing() as u16) as i16);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((total as u16) as i16);

    if limit_abs <= stepped_abs {
        call2(
            vmethod(this, 0x60, 0xD4),
            this as u32,
            rel(STATE_CLOSE_WAIT),
        );
    }
}


/// Registers the four states of the gate in link order: CloseWait, Open, OpenWait and Close. All
/// four share the class vtable and the same destructor callback.
///
/// # Original
/// - Ghidra: `FUN_80ad9e60` at `0x80AD9E60` (824 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad9e60_FUN_80ad9e60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates four `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data and readable parameter blocks/name strings.
///
/// # Confidence
/// high - four `daEnOnewayGate_c::StateID_*` strings.
pub unsafe fn register_oneway_gate_states() {
    register_state(
        rel(0x80B7_6838),
        rel(STATE_CLOSE_WAIT_2 as usize),
        rel(STR_DA_EN_ONEWAY_GATE_C_STATE_ID_CLOSE_WAIT as usize), // StateID_CloseW (truncated)
        rel(0x80B5_E1D8),
        rel(0x80B5_E0C0),
        rel(0x80AD_A1A0),
        None,
    );
    register_state(
        rel(0x80B7_6878),
        rel(STATE_OPEN as usize),
        rel(STR_DA_EN_ONEWAY_GATE_C_STATE_ID_OPEN as usize), // StateID_Open
        rel(0x80B5_E1D8),
        rel(0x80B5_E0E4),
        rel(0x80AD_A1A0),
        None,
    );
    register_state(
        rel(0x80B7_68B8),
        rel(STATE_OPEN_WAIT_2 as usize),
        rel(STR_DA_EN_ONEWAY_GATE_C_STATE_ID_OPEN_WAIT as usize), // StateID_OpenWa (truncated)
        rel(0x80B5_E1D8),
        rel(0x80B5_E108),
        rel(0x80AD_A1A0),
        None,
    );
    register_state(
        rel(0x80B7_68F8),
        rel(STATE_CLOSE_2 as usize),
        rel(STR_DA_EN_ONEWAY_GATE_C_STATE_ID_CLOSE as usize), // StateID_Close
        rel(0x80B5_E1D8),
        rel(0x80B5_E12C),
        rel(0x80AD_A1A0),
        None,
    );
}

/// Constructor. Allocates the gate actor, runs the base constructor, installs the class vtable,
/// then initialises the model heap, clears the direction-independent archive word, constructs the
/// static model and the bg_ctr container.
///
/// # Original
/// - Ghidra: `FUN_80ad9010` at `0x80AD9010` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad9010_FUN_80ad9010.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates `0x640` bytes and initialises four sub-objects.
///
/// # Safety
/// The allocator and the three initialisers must be callable.
///
/// # Confidence
/// high - the size, the vtable and all four initialisers are literal.
pub unsafe fn da_en_oneway_gate_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x640) as usize;
    let gate = DaEnOnewayGate::at(actor);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + DActor::OFFSET_VPTR, rel(EN80_VT_80B5DE40));
        call1(D_HEAP_ALLOCATOR_CT, gate.heap_addr());
        gate.set_res_file(0);
        call1(SMDL_CT, gate.static_mdl_addr());
        call1(D_BG_CTR_CT, gate.bg_ctr_addr());
    }
    actor
}

/// Loads the ben model archive, looks up the model named by the actor's facing side, creates the
/// static model on the heap, sets its soft light and closes the heap.
///
/// # Original
/// - Ghidra: `FUN_80ad9130` at `0x80AD9130` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad9130_FUN_80ad9130.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - ben actor; side byte `+0x348`, model block `+0x524`,
///   archive word `+0x540`, animation holder `+0x544`.
///
/// # Side effects
/// Loads a BRRES archive, stores its handle and binds one clip.
///
/// # Safety
/// The model block, the archive helper and the clip table must be valid.
///
/// # Confidence
/// medium - the call order and the string addresses are literal; the argument
/// roles of `0x800DF180` and the unwritten words of the binding record are
/// `// inferred:`.
pub unsafe fn oneway_gate_load_ben_model_80ad9130(this: usize) {
    let gate = DaEnOnewayGate::at(this);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        gate.heap_addr(),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP),
        0,
        0x20,
    );
    let archive = call3(
        D_RES_GET_RES,
        platform::read_u32(RES_MANAGER).wrapping_add(4),
        rel(STR_BEN),
        rel(STR_G3D_BEN_BRRES),
    );
    gate.set_res_file(archive);

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let clip_name = Tbl80B5DE20::at(rel(EN80_PTR_80B5DE20)).arr_0(side);
    let clip = call2(RES_FILE_GET_RES_MDL, (this + 0x540) as u32, clip_name);

    // observed: only the first word of the binding record is written here.
    let mut binding = GuestLocal::new([0u32; 4]);
    binding[0] = clip;
    call6(
        SMDL_CREATE,
        gate.static_mdl_addr(),
        binding.as_ptr() as u32,
        gate.heap_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_MAP_OBJ, gate.static_mdl_addr());
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, gate.heap_addr());
}

/// Moves the gate by one 16-unit step in the direction given by direction. The four step vectors
/// are built on first use.
///
/// # Original
/// - Ghidra: `FUN_80ad93c0` at `0x80AD93C0` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad93c0_FUN_80ad93c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - ben actor; direction word `+0x550`, position `+0xAC/+0xB0`.
///
/// # Side effects
/// May fill the `0x80B76940` table, then writes `+0xAC` and `+0xB0`.
///
/// # Safety
/// The BSS table must be writable and `+0x550` must be within `0..4`.
///
/// # Confidence
/// high - the guard, all eight table words and both adds are literal; the
/// values were read from the REL image.
pub unsafe fn oneway_gate_step_position_by_direction_80ad93c0(this: usize) {
    let pos = DBaseActor::at(this).pos();
    let gate = DaEnOnewayGate::at(this);
    if platform::read_u8(rel(EN80_BSS_80B76938)) == 0 {
        write_f32(rel(EN80_BSS_80B76940), ro_f32(F_0));
        Tbl80B76940::at(rel(EN80_BSS_80B76940)).set_unk_4(ro_f32(F_NEG_16));
        Tbl80B76940::at(rel(EN80_BSS_80B76940)).set_unk_8(ro_f32(F_0));
        Tbl80B76940::at(rel(EN80_BSS_80B76940)).set_unk_c(ro_f32(F_16));
        Tbl80B76940::at(rel(EN80_BSS_80B76940)).set_unk_10(ro_f32(F_16));
        Tbl80B76940::at(rel(EN80_BSS_80B76940)).set_unk_14(ro_f32(F_0));
        Tbl80B76940::at(rel(EN80_BSS_80B76940)).set_unk_18(ro_f32(F_NEG_16));
        Tbl80B76940::at(rel(EN80_BSS_80B76940)).set_unk_1c(ro_f32(F_0));
        platform::write_u8(rel(EN80_BSS_80B76938), 1);
    }

    let index = ((gate.direction() as u32) as i32) as usize;
    let dx = read_f32(rel(EN80_BSS_80B76940) + index * 8);
    let dy = read_f32(rel(EN80_BSS_80B76940) + 0x04 + index * 8);
    pos.set_x(pos.x() + dx);
    pos.set_y(pos.y() + dy);
}

/// Sets the gate's z angle from direction: 0 for direction 0 and 180 degrees for direction 1.
///
/// # Original
/// - Ghidra: `FUN_80ad9450` at `0x80AD9450` (28 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad9450_FUN_80ad9450.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - ben actor; direction word `+0x550`.
///
/// # Side effects
/// Writes the facing angle `+0x104`.
///
/// # Safety
/// `+0x550` must be `0` or `1`.
///
/// # Confidence
/// high - one indexed halfword load and one store.
pub unsafe fn set_angle_z_from_direction_80ad9450(this: usize) {
    let gate = DaEnOnewayGate::at(this);
    let index = ((gate.direction() as u32) as i32) as usize;
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((platform::read_u16(rel(EN80_DAT_80B30A18) + index * 2)) as i16);
}

/// Builds two lookup tables on first use, then installs the contact animator on bg_ctr over the box
/// from -8 to 40 with half-extent 8, registers the three contact callbacks and enables the
/// animator.
///
/// # Original
/// - Ghidra: `FUN_80ad9470` at `0x80AD9470` (272 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad9470_FUN_80ad9470.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - ben actor; animator object `+0x558`.
///
/// # Side effects
/// May fill two BSS tables and installs/enables the animator.
///
/// # Safety
/// The BSS tables must be writable and the animator callbacks callable.
///
/// # Confidence
/// high - every table word, the four float arguments and the three callback
/// addresses are literal.
pub unsafe fn oneway_gate_install_bg_ctr_with_contact_callbacks_80ad9470(this: usize) {
    let gate = DaEnOnewayGate::at(this);
    if platform::read_u8(rel(EN80_BSS_80B76960)) == 0 {
        write_f32(rel(EN80_BSS_80B76968), ro_f32(F_NEG_8));
        Tbl80B76968::at(rel(EN80_BSS_80B76968)).set_unk_4(ro_f32(F_40));
        Tbl80B76968::at(rel(EN80_BSS_80B76968)).set_unk_8(ro_f32(F_NEG_8));
        Tbl80B76968::at(rel(EN80_BSS_80B76968)).set_unk_c(ro_f32(F_NEG_8));
        Tbl80B76968::at(rel(EN80_BSS_80B76968)).set_unk_10(ro_f32(F_NEG_40));
        Tbl80B76968::at(rel(EN80_BSS_80B76968)).set_unk_14(ro_f32(F_8));
        Tbl80B76968::at(rel(EN80_BSS_80B76968)).set_unk_18(ro_f32(F_8));
        Tbl80B76968::at(rel(EN80_BSS_80B76968)).set_unk_1c(ro_f32(F_8));
        platform::write_u8(rel(EN80_BSS_80B76960), 1);
    }

    if platform::read_u8(rel(EN80_BSS_80B76988)) == 0 {
        write_f32(rel(EN80_BSS_80B76990), ro_f32(F_16));
        Tbl80B76990::at(rel(EN80_BSS_80B76990)).set_unk_4(ro_f32(F_NEG_32));
        Tbl80B76990::at(rel(EN80_BSS_80B76990)).set_unk_8(ro_f32(F_16));
        Tbl80B76990::at(rel(EN80_BSS_80B76990)).set_unk_c(ro_f32(F_NEG_32));
        Tbl80B76990::at(rel(EN80_BSS_80B76990)).set_unk_10(ro_f32(F_32));
        Tbl80B76990::at(rel(EN80_BSS_80B76990)).set_unk_14(ro_f32(F_NEG_16));
        Tbl80B76990::at(rel(EN80_BSS_80B76990)).set_unk_18(ro_f32(F_32));
        Tbl80B76990::at(rel(EN80_BSS_80B76990)).set_unk_1c(ro_f32(F_NEG_16));
        platform::write_u8(rel(EN80_BSS_80B76988), 1);
    }

    call12_f64x4(
        D_BG_CTR_SET_8007FA40,
        ro_f32(F_NEG_8) as f64,
        ro_f32(F_40) as f64,
        ro_f32(F_8) as f64,
        ro_f32(F_8) as f64,
        gate.bg_ctr_addr(),
        this as u32,
        rel(EN80_FN_80AD9580) as u32,
        rel(EN80_FN_80AD9660) as u32,
        rel(EN80_FN_80AD9740) as u32,
        1,
        0,
        0,
    );
    call1(D_BG_CTR_ENTRY, gate.bg_ctr_addr());
}

/// First contact callback. It acts only when the contacting actor's kind is 1 or 2 and the gate is
/// in CloseWait. Then, for direction 2 on facing side 1, or direction 3 on facing side 0, the gate
/// switches to Open.
///
/// # Original
/// - Ghidra: `FUN_80ad9580` at `0x80AD9580` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad9580_FUN_80ad9580.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - ben actor; direction `+0x550`, side `+0x348`.
/// - `other` - the contacting actor; its mode byte is `+0x38C`.
///
/// # Side effects
/// May change the actor state through class slot `+0xD4`.
///
/// # Safety
/// Both vtables and both name words must be valid.
///
/// # Confidence
/// high - every guard, the direction/side pairs and the state key are literal.
pub unsafe fn oneway_gate_contact_open_if_dir2_side1_or_dir3_side0_80ad9580(this: usize, other: usize) {
    let gate = DaEnOnewayGate::at(this);
    let mode = DActor::at(other).kind();
    if mode != 1 && mode != 2 {
        return;
    }

    let sub = (this + 0x394) as u32;
    let child = call1(vmethod(sub as usize, 0, 0x28), sub) as usize;
    let answer = call2(
        vmethod(child, 0, 0x14),
        child as u32,
        rel(STATE_CLOSE_WAIT),
    );
    if answer == 0 {
        return;
    }

    let direction = (gate.direction() as u32) as i32;
    let side = crate::game::layouts::DActor::at(this as usize).facing();
    if (direction == 2 && side == 1) || (direction == 3 && side == 0) {
        call2(
            vmethod(this, 0x60, 0xD4),
            this as u32,
            rel(STATE_OPEN_2),
        );
    }
}

/// Second contact callback, the mirror of the first: for direction 2 on facing side 0, or direction
/// 3 on facing side 1, the gate switches to Open, under the same kind and CloseWait guards.
///
/// # Original
/// - Ghidra: `FUN_80ad9660` at `0x80AD9660` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad9660_FUN_80ad9660.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - ben actor; direction `+0x550`, side `+0x348`.
/// - `other` - the contacting actor; its mode byte is `+0x38C`.
///
/// # Side effects
/// May change the actor state through class slot `+0xD4`.
///
/// # Safety
/// Both vtables and both name words must be valid.
///
/// # Confidence
/// high - identical to [`oneway_gate_contact_open_if_dir2_side1_or_dir3_side0_80ad9580`] except for the two side values, which
/// are literal.
pub unsafe fn oneway_gate_contact_open_if_dir2_side0_or_dir3_side1_80ad9660(this: usize, other: usize) {
    let gate = DaEnOnewayGate::at(this);
    let mode = DActor::at(other).kind();
    if mode != 1 && mode != 2 {
        return;
    }

    let sub = (this + 0x394) as u32;
    let child = call1(vmethod(sub as usize, 0, 0x28), sub) as usize;
    let answer = call2(
        vmethod(child, 0, 0x14),
        child as u32,
        rel(STATE_CLOSE_WAIT),
    );
    if answer == 0 {
        return;
    }

    let direction = (gate.direction() as u32) as i32;
    let side = crate::game::layouts::DActor::at(this as usize).facing();
    if (direction == 2 && side == 0) || (direction == 3 && side == 1) {
        call2(
            vmethod(this, 0x60, 0xD4),
            this as u32,
            rel(STATE_OPEN_2),
        );
    }
}

/// Third contact callback. Under the same guards it compares the gate's x with the contacting
/// actor's x; the comparison depends on direction and facing side, and a true result switches the
/// gate to Open. Directions other than 0 and 1 never switch.
///
/// # Original
/// - Ghidra: `FUN_80ad9740` at `0x80AD9740` (364 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad9740_FUN_80ad9740.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - ben actor; direction `+0x550`, side `+0x348`, x at `+0xAC`.
/// - `other` - the contacting actor; x at `+0xAC`, mode at `+0x38C`.
///
/// # Side effects
/// May change the actor state through class slot `+0xD4`.
///
/// # Safety
/// Both vtables and both name words must be valid.
///
/// # Confidence
/// high - all four comparisons, both directions and the state key are literal.
pub unsafe fn oneway_gate_contact_open_if_x_order_80ad9740(this: usize, other: usize) {
    let gate = DaEnOnewayGate::at(this);
    let mode = DActor::at(other).kind();
    if mode != 1 && mode != 2 {
        return;
    }

    let sub = (this + 0x394) as u32;
    let child = call1(vmethod(sub as usize, 0, 0x28), sub) as usize;
    let answer = call2(
        vmethod(child, 0, 0x14),
        child as u32,
        rel(STATE_CLOSE_WAIT),
    );
    if answer == 0 {
        return;
    }

    let direction = (gate.direction() as u32) as i32;
    let side = crate::game::layouts::DActor::at(this as usize).facing();
    let own_x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let other_x = DBaseActor::at(other).pos().x();

    let touching = if direction == 0 {
        if side == 0 {
            other_x < own_x
        } else {
            own_x < other_x
        }
    } else if direction == 1 {
        if side == 0 {
            own_x < other_x
        } else {
            other_x < own_x
        }
    } else {
        false
    };

    if touching {
        call2(
            vmethod(this, 0x60, 0xD4),
            this as u32,
            rel(STATE_OPEN_2),
        );
    }
}

/// State-descriptor callback: when given a state object, clears its record and frees it when the
/// mode is positive. Returns the state.
///
/// # Original
/// - Ghidra: `FUN_80ada1a0` at `0x80ADA1A0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ada1a0_FUN_80ada1a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: the actor being destroyed; may be null.
/// - `mode`: positive values also release the storage.
///
/// # Returns
/// `object`, unchanged.
///
/// # Safety
/// `object` must be null or a fully constructed actor of this class.
///
/// # Confidence
/// high - the guard, the teardown call and the mode test are literal.
pub unsafe fn s_f_state_virtual_id_da_en_oneway_gate_destruct(object: usize, mode: i32) -> usize {
    if object != 0 {
        call2(S_STATE_ID_DT, object as u32, 0);
        if mode > 0 {
            call1(DL, object as u32);
        }
    }
    object
}

/// Forwards a payload word through the object's embedded interface descriptor (the execute entry).
///
/// # Original
/// - Ghidra: `FUN_80ada2c0` at `0x80ADA2C0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ada2c0_FUN_80ada2c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - the reshuffle is literal; neither the target's role nor the hidden
/// `r12` this-adjust pointer is established.
pub unsafe fn s_f_state_id_da_en_oneway_gate_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Forwards a payload word through the object's embedded interface descriptor (the finalize entry).
///
/// # Original
/// - Ghidra: `FUN_80ada2f0` at `0x80ADA2F0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ada2f0_FUN_80ada2f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - same literal reshuffle as [`s_f_state_id_da_en_oneway_gate_execute_state`]; only the address differs.
pub unsafe fn s_f_state_id_da_en_oneway_gate_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

// --- 129b.10 `0x80AD98B0` four-player overlap probe -------------------------

/// Tests the gate's box for the current direction and facing side against the four player actors.
/// For each player it checks horizontal overlap with the player's half-width of 8 and vertical
/// overlap with the player's box height. Returns 0 when any player overlaps and 1 otherwise. The
/// two box tables are built on first use.
///
/// # Original
/// - Ghidra: `FUN_80ad98b0` at `0x80AD98B0` (544 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad98b0_FUN_80ad98b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the container/actor; `+0x348` side byte, `+0x550` slot word,
///   `+0xAC`/`+0xB0` world position.
///
/// # Returns
/// `0` when a player overlaps, `1` when none does.
///
/// # Side effects
/// Fills the two BSS offset tables once; otherwise reads only.
///
/// # Safety
/// `0x8005F900` and the player actors must be live.
///
/// # Confidence
/// high - the self-initialising tables, the `8.0` box and all four
/// comparisons are literal; the five `stfd`/`psq_st` pairs are spills.
pub unsafe fn oneway_gate_is_box_clear_of_players_80ad98b0(this: usize) -> u32 {
    let pos = DBaseActor::at(this).pos();
    let gate = DaEnOnewayGate::at(this);
    if platform::read_u8(rel(0x80B7_69B0)) == 0 {
        let order = [0usize, 1, 2, 3, 2, 1, 0, 3, 2, 1, 0, 3, 2, 3, 0, 1];
        let pool = [rel(0x80B3_0A20usize), rel(0x80B3_0A24), rel(0x80B3_0A28), rel(F_8_2)];
        for (i, entry) in order.iter().enumerate() {
            Tbl80B769B8::at(rel(0x80B7_69B8)).set_arr_0(i, read_f32(pool[*entry]));
        }
        platform::write_u8(rel(0x80B7_69B0), 1);
    }
    if platform::read_u8(rel(0x80B7_69F8)) == 0 {
        let order = [1usize, 0, 3, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 2, 1, 0];
        let pool = [rel(0x80B3_0A20usize), rel(0x80B3_0A24), rel(0x80B3_0A28), rel(F_8_2)];
        for (i, entry) in order.iter().enumerate() {
            Tbl80B76A00::at(rel(0x80B7_6A00)).set_arr_0(i, read_f32(pool[*entry]));
        }
        platform::write_u8(rel(0x80B7_69F8), 1);
    }

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let slot = (gate.direction() as u32) as usize;
    let index = side * 8 + slot * 2;
    let x = pos.x();
    let y = pos.y();
    let x0 = x + Tbl80B769B8::at(rel(0x80B7_69B8)).arr_0(index);
    let x1 = x + Tbl80B76A00::at(rel(0x80B7_6A00)).arr_0(index);
    let y0 = y + Tbl80B769B8::at(rel(0x80B7_69B8)).arr_0(index + 1);
    let y1 = y + Tbl80B76A00::at(rel(0x80B7_6A00)).arr_0(index + 1);
    let half = ro_f32(F_8_2);

    for i in 0..4 {
        let player = call1(DA_PY_MNG_GET_PLAYER, i as u32) as usize;
        if player == 0 {
            continue;
        }
        let px = OnewayGatePlayer::at(player).pos_x();
        let py = OnewayGatePlayer::at(player).pos_y();
        if x0 <= px + half
            && px - half <= x1
            && y1 <= py + OnewayGatePlayer::at(player).box_h()
            && py <= y0
        {
            return 0;
        }
    }
    1
}
