//! `daBattleItem_c`: 9 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DBaseActor, DaBattleItem};
use crate::game::bases::*;


/// Runs one frame of the treasure-box actor and refreshes its two effects.
///
/// Calls the two generic actor steps `0x8006CDE0`/`0x8006CD40`, switches to the
/// state record `0x80828150` while the timer `+0xEC` is still at or below
/// `0.0`, advances the `+0x3F0` sub-object through its `+0x1C` slot, and
/// re-emits the two `treasurebox` effects through [`battle_item_emit_treasurebox_effects`].
///
/// # Original
/// - Ghidra: `FUN_8064d0a0` at `0x8064D0A0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064d0a0_FUN_8064d0a0.c`
///
/// # Arguments
/// * `this` - the treasure-box actor; timer `+0xEC`, interface `+0x394`,
///   sub-object `+0x3F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two actor steps, the state record dispatch, the sub-object advance and the
/// two effects re-emitted by [`battle_item_emit_treasurebox_effects`].
///
/// # Safety
/// `+0x394` and `+0x3F0` must expose live vtables with slots `+0x18`/`+0x1C`,
/// and the effect holders used by [`battle_item_emit_treasurebox_effects`] must be live.
///
/// # Confidence
/// high - the two generic calls, the `<= 0.0` test against `0x807C8630` and the
/// two vtable slots are literal.
pub unsafe fn da_battle_item_execute_state_up_move(this: usize) {
    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8006_CD40, this);

    // observed: `0x807C8630` is 0.0f.
    if DBaseActor::at(this).speed().y() <= platform::read_f32(crate::platform::rel(0x807C_8630)) {
        vmethod1(this + DaBattleItem::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8082_8150));
    }
    vmethod0(this + DaBattleItem::OFFSET_UNK_3F0, 0x1C);
    crate::platform::in_frame(crate::platform::rel(0x8064_CF50u32), || battle_item_emit_treasurebox_effects(this, 0));
}

/// Tears down one attachment slot and advances the treasure-box state.
///
/// # Original
/// - Ghidra: `FUN_8064d150` at `0x8064D150` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064d150_FUN_8064d150.c`
///
/// # Arguments
/// * `this` - treasure-box owner with the `+0x3F0` attachment.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls virtual slot `+0x1C` of `this + 0x3F0`, then `battle_item_emit_treasurebox_effects(this, 1)`.
///
/// # Safety
/// The `+0x3F0` sub-object must be live.
///
/// # Confidence
/// high - both calls and the slot are literal.
pub unsafe fn da_battle_item_execute_state_wait(this: usize) {
    vmethod0(this + DaBattleItem::OFFSET_UNK_3F0, 0x1C);
    crate::platform::in_frame(crate::platform::rel(0x8064_CF50u32), || battle_item_emit_treasurebox_effects(this, 1));
}


/// Destroys a resource owner, then releases it when the count is positive.
///
/// Same 22-instruction shape as [`b_gpolygon_destroy_owner`]; the shipped image carries one
/// copy per owning class.
///
/// # Original
/// - Ghidra: `FUN_8064d460` at `0x8064D460` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064d460_FUN_8064d460.c`
///
/// # Arguments
/// * `this` - the resource owner, or `0`.
/// * `amount` - element count; the release call runs only when it is positive.
///
/// # Returns
/// `this`, so callers can chain the null test.
///
/// # Safety
/// A non-null `this` must be accepted by `0x8015F800` and `0x802B9280`.
///
/// # Confidence
/// high - the two callees and both guards are literal.
pub unsafe fn battle_item_destroy_owner(this: usize, amount: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if amount > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8064d580` at `0x8064D580` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064d580_FUN_8064d580.c`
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
pub unsafe fn call_interface_slot_18_8064d580(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8064d5b0` at `0x8064D5B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064d5b0_FUN_8064d5b0.c`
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
/// - Ghidra: `FUN_8064d5b0` at `0x8064D5B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064d5b0_FUN_8064d5b0.c`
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
pub unsafe fn call_interface_slot_24_8064d5b0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Releases the `MG_kinopio` model interface.
///
/// # Original
/// - Ghidra: `FUN_8064cc00` at `0x8064cc00` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064cc00_FUN_8064cc00.c`
///
/// # Arguments
/// * `this` - `MG_kinopio` actor.
///
/// # Returns
/// `1`, matching the C.
///
/// # Side effects
/// Calls the virtual slot `+0x10` on `+0x394`.
///
/// # Safety
/// `this + 0x394` must be a live object with a valid vtable.
///
/// # Confidence
/// medium - the slot and the return are literal; the export drops the receiver
/// argument, which is restored to `this + 0x394` here.
pub unsafe fn battle_item_release_kinopio_model(this: usize) -> u32 {
    // observed: the C spells the call with no argument list.
    vmethod0(this + DaBattleItem::OFFSET_UNK_394, 0x10);
    1
}

/// Copies the actor transform into the `+0x3F0` pane and applies its colour.
///
/// # Original
/// - Ghidra: `FUN_8064cc30` at `0x8064cc30` (284 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064cc30_FUN_8064cc30.c`
///
/// # Arguments
/// * `this` - `MG_kinopio` actor.
///
/// # Returns
/// `1`, matching the C.
///
/// # Side effects
/// Rebuilds `+0x7C` from `+0xAC..+0xB4` and `+0x100..+0x104`, copies it into
/// `+0x3F0`, writes the colour word `0x807C860C` (variant `4`) or `0x807C8610`,
/// and calls the `+0x14` virtual.
///
/// # Safety
/// `this` must be a live actor with an initialised `+0x3F0` pane object.
///
/// # Confidence
/// medium - the offsets and constants are literal; the three `0x8016Exxx`
/// calls are `// inferred:` as rotation writers from the neighbouring
/// [`bind_waterbubble_animation_8064b5e0`] body.
pub unsafe fn battle_item_copy_transform_to_pane(this: usize) -> u32 {
    let base_actor = DBaseActor::at(this);
    let x = base_actor.pos().x();
    let y = base_actor.pos().y();
    let z = base_actor.pos().z();
    let mut rot_x = crate::platform::GuestLocal::new( (base_actor.angle().x() as u16));
    let mut rot_y = crate::platform::GuestLocal::new( (base_actor.angle().y() as u16));
    let mut rot_z = crate::platform::GuestLocal::new( (base_actor.angle().z() as u16));
    let mut colour = if DaBattleItem::at(this).unk_6e4() == 4 {
        platform::read_u32(crate::platform::rel(0x807C_860C))
    } else {
        platform::read_u32(crate::platform::rel(0x807C_8610))
    };
    let mut triple = crate::platform::GuestLocal::new( [colour; 3]);
    call_f32x3_u32(0x801C_0BD0, x, y, z, (this + DBaseActor::OFFSET_MATRIX) as u32);
    abi_call2!(0x8016_ECB0, this + DBaseActor::OFFSET_MATRIX, (rot_x.as_mut_ptr() as *mut u16) as u32);
    abi_call2!(0x8016_EDD0, this + DBaseActor::OFFSET_MATRIX, (rot_y.as_mut_ptr() as *mut u16) as u32);
    abi_call2!(0x8016_EEF0, this + DBaseActor::OFFSET_MATRIX, (rot_z.as_mut_ptr() as *mut u16) as u32);
    abi_call2!(0x8016_A170, this + DaBattleItem::OFFSET_UNK_3F0, this + DBaseActor::OFFSET_MATRIX);
    abi_call2!(
        0x8016_A150,
        this + DaBattleItem::OFFSET_UNK_3F0,
        (triple.as_mut_ptr() as *mut [u32; 3]) as *mut u32 as u32
    );
    abi_call2!(0x8016_A1A0, this + DaBattleItem::OFFSET_UNK_3F0, 0);
    vmethod0(this + DaBattleItem::OFFSET_UNK_3F0, 0x14);
    1
}

/// Loads one of the three `I_kinoko` variant models and its animation clips.
///
/// The variant index at `+0x6E4` (0..4) selects an archive pane, a BRRES path
/// and a body pane out of three parallel pointer tables at `0x807E43AC`,
/// `0x807E444C` and `0x807E447C`. The body opens the `+0x3D0` render block,
/// loads the archive into `+0x3EC`, builds the body model and its `+0x3F0`
/// animation object, binds the `wait2` clip at `+0x430`, and for variants `0`
/// and `4` also builds the `I_kinoko_switch` animation at `+0x468`, installs it
/// on the model through virtual `+0x18`, and sets its frame pair (`2.0` for
/// variant `4`, `0.0` otherwise).
///
/// # Original
/// - Ghidra: `FUN_8064cd60` at `0x8064CD60` (488 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064cd60_FUN_8064cd60.c`
///
/// # Arguments
/// * `this` - the `I_kinoko` power-up actor; `+0x6E4` is the variant index.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x3EC`, `+0x3F0`, `+0x430`, `+0x468` and the render block `+0x3D0`.
///
/// # Safety
/// `this` must be live and `[0x8042A038]` (the stage archive table) readable.
///
/// # Confidence
/// medium - every table address, call and store is literal; the variant meanings
/// (which pane belongs to which power-up) are inferred from the strings in the
/// three tables, and `0x80166830`/`0x80166BD0`/`0x80166EF0` are named by address
/// only.
pub unsafe fn battle_item_load_kinoko_model(this: usize) {
    let variant = crate::game::layouts::RecBattleItemLoadKinokoModelThis::at(this as usize).unk_6e4() as usize;

    // Render block; the fourth argument is the *value* at 0x80377C48.
    abi_call6!(
        0x8016_A7F0,
        this + DaBattleItem::OFFSET_UNK_3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
        0,
    );

    // Archive pane and BRRES path come from two 5-entry pointer tables.
    let pane = crate::game::layouts::RecBattleItemLoadKinokoModelBlock::at(crate::platform::rel(0x807E_43AC)).unk_0(variant);
    let archive = crate::game::layouts::RecBattleItemLoadKinokoModelBlock::at(crate::platform::rel(0x807E_444C)).unk_0(variant);
    let handle = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        pane,
        archive,
    );
    DaBattleItem::at(this).set_unk_3ec(handle);

    let mut model = crate::platform::GuestLocal::new( abi_call2!(
        0x8023_9E30,
        this + DaBattleItem::OFFSET_UNK_3EC,
        crate::game::layouts::RecBattleItemLoadKinokoModelBlock::at(crate::platform::rel(0x807E_447C)).unk_0(variant),
    ));
    abi_call6!(
        0x8016_9D90,
        this + DaBattleItem::OFFSET_UNK_3F0,
        (model.as_mut_ptr() as *mut u32) as u32,
        this + DaBattleItem::OFFSET_UNK_3D0,
        crate::game::layouts::RecBattleItemLoadKinokoModelBlock::at(crate::platform::rel(0x807C_8614)).unk_0(variant),
        1,
        0,
    );
    abi_call1!(0x8006_4C10, this + DaBattleItem::OFFSET_UNK_3F0);

    // The shared "wait2" clip at +0x430.
    let mut wait_clip = crate::platform::GuestLocal::new( abi_call2!(0x8023_A0B0, this + DaBattleItem::OFFSET_UNK_3EC, crate::platform::rel(0x807E_4498u32)));
    let mut wait_model = crate::platform::GuestLocal::new( *model);
    abi_call5!(
        0x8016_50D0,
        this + DaBattleItem::OFFSET_UNK_430,
        (wait_model.as_mut_ptr() as *mut u32) as u32,
        (wait_clip.as_mut_ptr() as *mut u32) as u32,
        this + DaBattleItem::OFFSET_UNK_3D0,
        0,
    );
    abi_call4!(
        0x8016_51F0,
        this + DaBattleItem::OFFSET_UNK_430,
        this + DaBattleItem::OFFSET_UNK_3F0,
        (wait_clip.as_mut_ptr() as *mut u32) as u32,
        0,
    );
    call_f32_u32x2(0x8016_9F80, 1.0, (this + DaBattleItem::OFFSET_UNK_3F0) as u32, (this + DaBattleItem::OFFSET_UNK_430) as u32);

    // Variants 0 and 4 also carry the switch animation at +0x468.
    if variant == 0 || variant == 4 {
        let mut switch_anim = crate::platform::GuestLocal::new( abi_call2!(0x8023_A200, this + DaBattleItem::OFFSET_UNK_3EC, crate::platform::rel(0x807E_44A0u32)));
        let mut switch_model = crate::platform::GuestLocal::new( *model);
        abi_call6!(
            0x8016_6830,
            this + DaBattleItem::OFFSET_UNK_468,
            (switch_model.as_mut_ptr() as *mut u32) as u32,
            (switch_anim.as_mut_ptr() as *mut u32) as u32,
            this + DaBattleItem::OFFSET_UNK_3D0,
            0,
            1,
        );
        abi_call5!(
            0x8016_6BD0,
            this + DaBattleItem::OFFSET_UNK_468,
            this + DaBattleItem::OFFSET_UNK_3F0,
            (switch_anim.as_mut_ptr() as *mut u32) as u32,
            0,
            1,
        );
        // observed 0x8064CEE4/0x8064CEE8: `r3 = this+0x3F0`, `r4 = this+0x468`, and
        // `r5` is the leftover `&switch_anim` stack slot from 0x80166BD0.
        vmethod2(this + DaBattleItem::OFFSET_UNK_3F0, 0x18, (this + DaBattleItem::OFFSET_UNK_468) as u32, (switch_anim.as_mut_ptr() as *mut u32) as u32);
        let frame = if variant == 4 { 2.0 } else { 0.0 };
        call_f32_u32x2(0x8016_6EF0, frame, (this + DaBattleItem::OFFSET_UNK_468) as u32, 0);
        call_f32_u32x2(0x8016_6F10, 0.0, (this + DaBattleItem::OFFSET_UNK_468) as u32, 0);
    }

    abi_call1!(0x8016_A8E0, this + DaBattleItem::OFFSET_UNK_3D0);
}

// ---------------------------------------------------------------------------
// Wave 156: `0x8064` planner bucket (0x80649FD0..0x8064E470)
// ---------------------------------------------------------------------------

/// Emits the two `treasurebox` effects above the actor.
///
/// Builds the emit position from `+0xAC..+0xB4`, raising `y` by `8.0` (`4.0`
/// when the mode word `+0x6E4` is `4`), emits
/// `Wm_ob_treasureboxwait` through the `+0x494` holder, and - only when
/// `tail == 0` - emits `Wm_ob_treasureboxtail` through `+0x5BC`.
///
/// # Original
/// - Ghidra: `FUN_8064cf50` at `0x8064CF50` (216 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064cf50_FUN_8064cf50.c`
///
/// # Arguments
/// * `this` - the treasure-box actor; position `+0xAC..+0xB4`, wait-effect
///   holder `+0x494`, tail-effect holder `+0x5BC`, mode word `+0x6E4`.
/// * `tail` - `0` also emits the tail effect; any non-zero value skips it.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two element `+0xA0` dispatches with the built position.
///
/// # Safety
/// `+0x494` and (when `tail == 0`) `+0x5BC` must expose a live element vtable
/// with slot `+0xA0`.
///
/// # Confidence
/// high - the guards, the two offsets and both string addresses are literal.
pub unsafe fn battle_item_emit_treasurebox_effects(this: usize, tail: u32) {
    // observed: `0x807C863C` is 8.0f; `0x807C8638` is 4.0f.
    let lift = if DaBattleItem::at(this).unk_6e4() == 4 {
        platform::read_f32(crate::platform::rel(0x807C_8638))
    } else {
        platform::read_f32(crate::platform::rel(0x807C_863C))
    };

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    position[0] = crate::game::layouts::RecBattleItemEmitTreasureboxEffectsThis::at(this as usize).pos();
    position[1] = (DBaseActor::at(this).pos().y() + lift).to_bits();
    position[2] = crate::game::layouts::RecBattleItemEmitTreasureboxEffectsThis::at(this as usize).unk_b4();

    vmethod5(
        this + DaBattleItem::OFFSET_UNK_494,
        0xA0,
        crate::platform::rel(0x807E_44B0),
        0,
        position.as_ptr() as u32,
        0,
        0,
    );
    if tail == 0 {
        vmethod5(
            this + DaBattleItem::OFFSET_UNK_5BC,
            0xA0,
            crate::platform::rel(0x807E_44C8),
            0,
            position.as_ptr() as u32,
            0,
            0,
        );
    }
}
