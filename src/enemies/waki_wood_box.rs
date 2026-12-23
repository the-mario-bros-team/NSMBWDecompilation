//! `daWakiWoodBox_c`: 9 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


use super::common_ag::*;
use crate::game::layouts::{DBaseActor, DaWakiWoodBox};

/// The string box_iron_machine: the name passed to the BRRES loader and bound to the model (waki_wood_box_load_model_8074e8d0).
const BOX_NAME: usize = 0x8081_1F40;
/// The string g3d/box_iron_machine.brres, loaded by waki_wood_box_load_model_8074e8d0.
const BOX_BRRES: usize = 0x8081_1F24;
/// Float converted to u16 and used to reload hit_effect_timer when it expires (fn_8074ea10).
const HIT_EFFECT_RELOAD: usize = 0x807C_E6B0;
/// Float added to the actor x and y position before the model transform (waki_wood_box_place_model_8074e7d0).
const POSE_OFFSET: usize = 0x807C_E6B8;
/// Float added to the actor y position when the hit effect is spawned (waki_wood_box_call_80b29a10_above_position_8074e980).
const EFFECT_Y_OFFSET: usize = 0x807C_E6BC;

/// Ticks the box-iron-machine hit-effect timer.
///
/// # Original
/// `FUN_8074EA10`, `0x8074EA10`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074ea10_FUN_8074ea10.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - box-iron-machine object; timer `+0x51C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements the halfword timer when non-zero; at zero it reloads the timer
/// from the float constant at `0x807CE6B0` and calls [`waki_wood_box_call_80b29a10_above_position_8074e980`].
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the timer reload is the C's `(short)(int)` conversion of the constant.
pub unsafe fn da_waki_wood_box_execute_state_move(actor: usize) {
    let box_view = DaWakiWoodBox::at(actor);
    let mut timer = box_view.hit_effect_timer();
    if timer != 0 {
        timer = timer.wrapping_sub(1);
        box_view.set_hit_effect_timer(timer);
    }
    if timer == 0 {
        box_view.set_hit_effect_timer(platform::read_f32(crate::platform::rel(HIT_EFFECT_RELOAD)) as i32 as u16);
        platform::in_frame(crate::platform::rel(0x8074_E980u32), || waki_wood_box_call_80b29a10_above_position_8074e980(actor));
    }
}


/// Registers the `daWakiWoodBox_c::StateID_Move` state and four data words.
///
/// # Original
/// `FUN_8074EAF0`, `0x8074EAF0`, 320 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074eaf0_FUN_8074eaf0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the 0x30-byte descriptor at `0x80831A58` from `0x80812038..`, links
/// it with callback `0x8074EC30` and node `0x80831A48`, then copies two REL
/// constants into four BSS words at `0x80831A88..0x80831A94`.
///
/// # Safety
/// The BSS descriptor and the REL constants must be readable/writable; run
/// once.
///
/// # Confidence
/// high - the state name and all ten stores are explicit.
pub unsafe fn waki_wood_box_register_move_state_8074eaf0() {
    register_state_desc(
        crate::platform::rel(0x8083_1A58),
        crate::platform::rel(0x8081_205C),
        crate::platform::rel(0x8081_207C),
        crate::platform::rel(0x8081_2038),
        crate::platform::rel(0x8074_EC30),
        crate::platform::rel(0x8083_1A48),
    );

    // observed: two mirrored pairs of REL constants.
    platform::write_u32(crate::platform::rel(0x8083_1A88), platform::read_u32(crate::platform::rel(0x807C_E6C0)));
    platform::write_u32(crate::platform::rel(0x8083_1A8C), platform::read_u32(crate::platform::rel(EFFECT_Y_OFFSET)));
    platform::write_u32(crate::platform::rel(0x8083_1A90), platform::read_u32(crate::platform::rel(EFFECT_Y_OFFSET)));
    platform::write_u32(crate::platform::rel(0x8083_1A94), platform::read_u32(crate::platform::rel(0x807C_E6C0)));
}

/// Releases an actor and optionally deletes it from the actor manager.
///
/// # Original
/// `FUN_8074EC30`, `0x8074EC30`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074ec30_FUN_8074ec30.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - object to release; may be `0`.
/// * `count` - when positive, `0x802B9280` is also called.
///
/// # Returns
/// `actor`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(actor, 0)` for every non-null object and `0x802B9280`
/// when `count` is positive.
///
/// # Safety
/// `actor` must be null or a live object; `0x8015F800`/`0x802B9280` must be
/// valid for its type.
///
/// # Confidence
/// high - the null test, comma expression and conditional delete are explicit;
/// the exact semantics of both callees are `// unknown:`.
pub unsafe fn s_f_state_id_da_waki_wood_box_destruct(actor: usize, count: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8015_F800, actor, 0);
        if count > 0 {
            abi_call1!(0x802B_9280, actor);
        }
    }
    actor
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8074ed50` at `0x8074ED50` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074ed50_FUN_8074ed50.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8074ed50` at `0x8074ED50` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074ed50_FUN_8074ed50.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn s_f_state_id_da_waki_wood_box_execute_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8074ed80` at `0x8074ED80` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074ed80_FUN_8074ed80.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8074ed80` at `0x8074ED80` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074ed80_FUN_8074ed80.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn s_f_state_id_da_waki_wood_box_finalize_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Copies the box-iron-machine actor transform into its model.
///
/// # Original
/// `FUN_8074E7D0`, `0x8074E7D0`, 252 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074e7d0_FUN_8074e7d0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - box-iron-machine object; position `+0xAC..+0xB4`, rotation
///   halfwords `+0x100..+0x104`, height `+0x518`, model `+0x3F4`, scale/matrix
///   `+0x7C` and `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds the constant at `0x807CE6B8` to x and y, converts the position to a
/// matrix at `+0x7C`, applies the three Euler angles, then copies the transform
/// and scale into the model and enables it.
///
/// # Safety
/// `actor` must be live and the NW4R model initialised.
///
/// # Confidence
/// high - the position/angle order and every model call are explicit.
pub unsafe fn waki_wood_box_place_model_8074e7d0(actor: usize) {
    let body = DBaseActor::at(actor);
    let box_view = DaWakiWoodBox::at(actor);
    let mut position = crate::platform::GuestLocal::new( [
        body.pos().x() + platform::read_f32(crate::platform::rel(POSE_OFFSET)),
        body.pos().y() + platform::read_f32(crate::platform::rel(POSE_OFFSET)),
        box_view.height(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        (body.angle().x() as u16),
        (body.angle().y() as u16),
        (body.angle().z() as u16),
    ]);

    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        PSMTX_TRANS,
        position[0],
        position[1],
        position[2],
        body.matrix_addr(),
    );

    let mut angle_x = crate::platform::GuestLocal::new( [angles[0]]);
    abi_call2!(0x8016_ECB0, body.matrix_addr() as usize, angle_x.as_mut_ptr() as u32);
    let mut angle_y = crate::platform::GuestLocal::new( [angles[1]]);
    abi_call2!(0x8016_EDD0, body.matrix_addr() as usize, angle_y.as_mut_ptr() as u32);
    let mut angle_z = crate::platform::GuestLocal::new( [angles[2]]);
    abi_call2!(0x8016_EEF0, body.matrix_addr() as usize, angle_z.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, box_view.model_addr() as usize, body.matrix_addr() as usize);
    abi_call2!(0x8016_A150, box_view.model_addr() as usize, body.scale().addr as usize);
    abi_call2!(0x8016_A1A0, box_view.model_addr() as usize, 0);
}

/// Loads `g3d/box_iron_machine.brres` and binds its pane.
///
/// # Original
/// `FUN_8074E8D0`, `0x8074E8D0`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074e8d0_FUN_8074e8d0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - box-iron-machine object; accessor `+0x3D4`, resource `+0x3F0`,
///   model `+0x3F4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens accessor `+0x3D4` at priority `0x20`, loads the BRRES, binds the
/// `box_iron_machine` pane at priority `0x20`, finalises the model and closes
/// the accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the BRRES name, pane name, priority and all five calls are explicit.
pub unsafe fn waki_wood_box_load_model_8074e8d0(actor: usize) {
    let box_view = DaWakiWoodBox::at(actor);
    abi_call5!(
        0x8006_90C0,
        box_view.accessor_addr() as usize,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(BOX_NAME as u32),
        crate::platform::rel(BOX_BRRES as u32)
    );
    box_view.set_resource(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaWakiWoodBox::OFFSET_RESOURCE, crate::platform::rel(BOX_NAME as u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        box_view.model_addr() as usize,
        model_binding.as_mut_ptr() as u32,
        box_view.accessor_addr() as usize,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, box_view.model_addr() as usize);
    abi_call1!(0x8006_90E0, box_view.accessor_addr() as usize);
}

/// Spawns the box-iron-machine hit effect.
///
/// # Original
/// `FUN_8074E980`, `0x8074E980`, 104 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074e980_FUN_8074e980.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - box-iron-machine object; position `+0xAC..+0xB4`, type bits
///   `+0x04`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds `0x807CE6BC` to y, allocates effect type `4` through `0x800B2EE0`
/// and starts it through `0x80B29A10` with `(flags >> 8) & 0xF`.
///
/// # Safety
/// `actor` must be live; the effect system must be initialised.
///
/// # Confidence
/// high - the effect flag extraction and all three arguments are explicit;
/// `0x80B29A10` is outside this REL and is called by address.
pub unsafe fn waki_wood_box_call_80b29a10_above_position_8074e980(actor: usize) {
    let body = DBaseActor::at(actor);
    let box_view = DaWakiWoodBox::at(actor);
    // `addi r3,r1,8`: 0x80B29A10 hands it to 0x80064610, which keeps this
    // slot's address in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame(8, [
        body.pos().x(),
        body.pos().y() + platform::read_f32(crate::platform::rel(EFFECT_Y_OFFSET)),
        body.pos().z(),
    ]);
    let effect = abi_call1!(0x800B_2EE0, 4);
    abi_call3!(
        crate::platform::rel(0x80B2_9A10),
        position.as_mut_ptr() as u32,
        effect,
        (box_view.unk_4() >> 8) & 0xF
    );
}

/// Unlinks `this + 0x434` from its intrusive list and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_8074e7a0` at `0x8074E7A0` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074e7a0_FUN_8074e7a0.c`
///
/// # Arguments
/// * `this` - object whose `+0x434` link node is removed from the list.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// `0x8007F950` rewrites the neighbours' `+4`/`+8` links and publishes the new
/// head/tail words; its export is
/// `work/ghidra/main-gb/export/8007f950_FUN_8007f950.c`.
///
/// # Safety
/// `this` must be a live object with an initialised link node at `+0x434`.
///
/// # Confidence
/// high - the single call, its `addi r3,r3,0x434` argument and the `li r3,1`
/// return are literal.
pub unsafe fn waki_wood_box_unlink_list_node_8074e7a0(this: usize) -> u32 {
    let box_view = DaWakiWoodBox::at(this);
    abi_call1!(0x8007_F950, box_view.list_node_addr() as usize);
    1
}
