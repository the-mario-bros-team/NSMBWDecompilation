//! `daObjKameck_c`: 22 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec8070fab0HandleAddress, Rec80710290Event, RecDaObjKameckExecuteStateChangeBase, RecDaObjKameckExecuteStateChangeRow, RecDaObjKameckUnk7b0, RecResultOf8023b760ObjKameck};
use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DaObjKameck, FBase};
use crate::bosses::boss::actor_method;
use crate::game::bases::*;


/// Binds the `magic_boss_kameck_block` pane and starts the attack animation.
///
/// # Original
/// - Ghidra: `FUN_80710520` at `0x80710520` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80710520_FUN_80710520.c`
///
/// # Arguments
/// * `actor` - live block actor from `0x8070F370`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Looks the pane up in the model at `+0x540`, binds it into the animation object
/// at `+0x584` with `0x80167800`, starts frame `1.0` with `0x80167B40`, stores
/// `0.0` (`0x807CCA7C`) in the timer at `+0x1610` and rearms the range object at
/// `+0x5B0` with `0x8007F900`.
///
/// # Safety
/// `actor` and its model/animation objects must be live.
///
/// # Confidence
/// high - the pane name, the call order and the stored constant are literal.
pub unsafe fn da_obj_kameck_initialize_state_wait(actor: usize) {
    let mut pane = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A270, actor + DaObjKameck::OFFSET_RES_FILE, crate::platform::rel(0x8080_5DB8u32))]);
    abi_call5!(
        0x8016_7800,
        actor + DaObjKameck::OFFSET_TEX_SRT_ANIM,
        actor + DaObjKameck::OFFSET_MODEL,
        pane.as_mut_ptr() as u32,
        0,
        0
    );
    vmethod1(actor + DaObjKameck::OFFSET_MODEL, 0x18, (actor + DaObjKameck::OFFSET_TEX_SRT_ANIM) as u32);
    call_f32_u32x2(
        0x8016_7B40,
        platform::read_f32(crate::platform::rel(0x807C_CA78)),
        (actor + DaObjKameck::OFFSET_TEX_SRT_ANIM) as u32,
        0,
    );
    DaObjKameck::at(actor as usize).set_unk_1610(platform::read_f32(crate::platform::rel(0x807C_CA7C)));
    abi_call1!(0x8007_F900, actor + DaObjKameck::OFFSET_BG_COLLISION);
}

/// Per-frame update of the block: advances the model, refreshes the position and
/// either counts the timer down or retires the range.
///
/// When flag bit `4` of `+0x688` is clear the timer at `+0x1610` is reloaded from
/// the mode word `0x8082F76C` (`1` -> `1.0 - 0x8082F770`, `2` -> `0.0`).
/// Otherwise the range object at `+0x5B0` is released and the class switches to
/// `0x8082F808`.
///
/// # Original
/// - Ghidra: `FUN_807105c0` at `0x807105C0` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807105c0_FUN_807105c0.c`
///
/// # Arguments
/// * `actor` - live block actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances the `+0x584` animation (slot `+0x14`), refreshes the model transform
/// through `0x807103D0`, writes `+0x1610`, and either releases `+0x5B0` or
/// dispatches the class state slot `+0xD4`.
///
/// # Safety
/// `actor`, its animation object and both vtables must be live.
///
/// # Confidence
/// medium - the flag test, both timer stores and the state id are literal; the
/// transform helper `0x807103D0` is called by address because it is not
/// reconstructed here.
pub unsafe fn da_obj_kameck_execute_state_wait(actor: usize) {
    vmethod0(actor + DaObjKameck::OFFSET_TEX_SRT_ANIM, 0x14);
    // unknown: 0x807103D0 rebuilds the +0x7C transform from the record table; it
    // is called with the actor in r3 and is not reconstructed in this pass.
    abi_call1!(crate::platform::rel(0x8071_03D0), actor);

    if (DaObjKameck::at(actor as usize).unk_688() & 4) == 0 {
        let mode = platform::read_i32(crate::platform::rel(0x8082_F76C));
        if mode == 1 {
            DaObjKameck::at(actor as usize).set_unk_1610(platform::read_f32(crate::platform::rel(0x807C_CA78)) - platform::read_f32(crate::platform::rel(0x8082_F770)));
        } else if mode == 2 {
            DaObjKameck::at(actor as usize).set_unk_1610(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_CA7C))));
        }
    } else {
        abi_call1!(0x8007_F950, actor + DaObjKameck::OFFSET_BG_COLLISION);
        let dispatch = actor_method(actor, 0xD4);
        abi_call2!(dispatch, actor as u32, crate::platform::rel(0x8082_F808u32));
    }
}

/// Spawns the `Wm_ka_change_*` effect above the block and plays sound `0x590`.
///
/// The effect position is the actor position plus the record's grid coordinates
/// scaled by `8.0` (`16.0 * 0.5`): `+0x0C` gives the y offset (negated) and
/// `+0x08` the x offset, with `5500.0` (`0x807CCAA0`) added to z. The effect name
/// is chosen from the `(x, y)` pair `(2,1)`/`(4,2)`/`(6,2)`.
///
/// # Original
/// - Ghidra: `FUN_80710690` at `0x80710690` (532 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80710690_FUN_80710690.c`
///
/// # Arguments
/// * `actor` - live block actor; `+0x7B0` must point at its record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebinds the pane, writes the spawn position on the stack, emits the effect
/// through the `+0x7C0` interface slot `+0xA0` (six arguments), plays sound
/// `0x590` through `0x80198C30` and clears the counter at `+0x1614`.
///
/// # Safety
/// `actor`, its model, its `+0x7C0` interface and the sound system must be live.
///
/// # Confidence
/// high - the names, the two grid offsets, the vertical offset and the six
/// argument spawn call are literal; the ids stay `// unknown:`.
pub unsafe fn da_obj_kameck_initialize_state_change(actor: usize) {
    let mut pane = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A270, actor + DaObjKameck::OFFSET_RES_FILE, crate::platform::rel(0x8080_5DB8u32))]);
    abi_call5!(
        0x8016_7800,
        actor + DaObjKameck::OFFSET_TEX_SRT_ANIM,
        actor + DaObjKameck::OFFSET_MODEL,
        pane.as_mut_ptr() as u32,
        0,
        0
    );
    vmethod1(actor + DaObjKameck::OFFSET_MODEL, 0x18, (actor + DaObjKameck::OFFSET_TEX_SRT_ANIM) as u32);
    call_f32_u32x2(
        0x8016_7B40,
        platform::read_f32(crate::platform::rel(0x807C_CA78)),
        (actor + DaObjKameck::OFFSET_TEX_SRT_ANIM) as u32,
        0,
    );

    let record = DaObjKameck::at(actor as usize).unk_7b0() as usize;
    let column = (RecDaObjKameckUnk7b0::at(record).unk_c() as u32) as i32;
    let row = (RecDaObjKameckUnk7b0::at(record).unk_8() as u32) as i32;
    // observed: `16.0 * 0.5` is the literal `0x807CCA84 * 0x807CCA88` product and
    // the `^0x80000000` construction is a signed int-to-double conversion.
    let scale = platform::read_f32(crate::platform::rel(0x807C_CA84)) * platform::read_f32(crate::platform::rel(0x807C_CA88));
    let offset_x = scale * row as f32;
    let offset_y = -(scale * column as f32);

    let spawn = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor as usize).pos().x() + offset_x,
        DBaseActor::at(actor as usize).pos().y() + offset_y,
        DBaseActor::at(actor as usize).pos().z() + platform::read_f32(crate::platform::rel(0x807C_CAA0)),
    ]);

    let name: u32 = if row == 2 && column == 1 {
        crate::platform::rel(0x8080_5E08) // Wm_ka_change_s
    } else if row == 4 && column == 2 {
        crate::platform::rel(0x8080_5E18) // Wm_ka_change_m
    } else if row == 6 && column == 2 {
        crate::platform::rel(0x8080_5E28) // Wm_ka_change_l
    } else {
        crate::platform::rel(0x8080_5DB0) // empty string
    };

    let dispatch = ptr_at((DaObjKameck::at(actor).unk_7c0() as usize) + 0xA0);
    abi_call6!(
        dispatch,
        (actor + DaObjKameck::OFFSET_UNK_7C0) as u32,
        name,
        0,
        spawn.as_ptr() as u32,
        0,
        0
    );

    // observed: 0x8006CED0 fills a stack vector from the actor and that copy
    // (not `actor + 0xAC`) is what 0x8006A4B0 converts.
    let mut center = crate::platform::GuestLocal::at_frame_unwritten(0x20, [0u32; 3]);
    abi_call2!(0x8006_CED0, center.as_mut_ptr() as u32, actor);
    let mut sample = crate::platform::GuestLocal::at_frame_unwritten(0x10, [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, center.as_mut_ptr() as u32);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x590,
        sample.as_ptr() as u32,
        0
    );
    DaObjKameck::at(actor as usize).set_unk_1614((0) as i32);
}

/// Switches the block model and spawns the matching `Wm_ka_block_*` effect.
///
/// The `(x, y)` record pair selects the shake id (`7`/`8`/`9`), the model name
/// (`boss_kameck_block_S`/`_M`/`_L`) and the effect name
/// (`Wm_ka_block_s`/`_m`/`_l`). The effect is spawned at the bone position that
/// `0x800E78E0` reports for the model name.
///
/// # Original
/// - Ghidra: `FUN_80711270` at `0x80711270` (676 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80711270_FUN_80711270.c`
///
/// # Arguments
/// * `actor` - live block actor; `+0x7B0` must point at its record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the camera/shake helper `0x80092830`, asks `0x800E78E0` for a bone
/// position, spawns one effect with `0x8016C890`, releases the range at `+0x5B0`,
/// zeroes the timer at `+0x1610` and plays sound `0x592`.
///
/// # Safety
/// `actor`, its model and the effect/sound systems must be live.
///
/// # Confidence
/// medium - every name and id is literal; the meaning of the shake ids and of the
/// `0x80092830` arguments is `// unknown:`.
pub unsafe fn da_obj_kameck_initialize_state_crash(actor: usize) {
    let record = DaObjKameck::at(actor as usize).unk_7b0() as usize;
    let row = RecDaObjKameckUnk7b0::at(record).unk_8();
    let column = RecDaObjKameckUnk7b0::at(record).unk_c();

    let mut position = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call2!(0x8006_CED0, position.as_mut_ptr() as u32, actor);

    // observed: the last branch turns the `(6,2)` test into `9` with
    // `(int)(-v | v) >> 31 & 9`.
    let shake = if row == 2 && column == 1 {
        7
    } else if row == 4 && column == 2 {
        8
    } else if row == 6 && column == 2 {
        9
    } else {
        0
    };
    abi_call4!(
        0x8009_2830,
        platform::read_u32(0x8042_9EE8),
        position.as_mut_ptr() as u32,
        shake,
        0xFFFF_FFFF
    );

    let model: u32 = if row == 2 && column == 1 {
        crate::platform::rel(0x8080_5D74) // boss_kameck_block_S
    } else if row == 4 && column == 2 {
        crate::platform::rel(0x8080_5D88) // boss_kameck_block_M
    } else if row == 6 && column == 2 {
        crate::platform::rel(0x8080_5D9C) // boss_kameck_block_L
    } else {
        crate::platform::rel(0x8080_5DB0) // empty string
    };
    let mut bone = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call4!(
        0x800E_78E0,
        bone.as_mut_ptr() as u32,
        actor + DaObjKameck::OFFSET_MODEL,
        model,
        0x8037_7DC8
    );
    // observed: the C copies the three bone words over the sampled position.
    *position = [
        f32::from_bits(bone[0]),
        f32::from_bits(bone[1]),
        f32::from_bits(bone[2]),
    ];

    let effect: u32 = if row == 2 && column == 1 {
        crate::platform::rel(0x8080_5E70) // Wm_ka_block_s
    } else if row == 4 && column == 2 {
        crate::platform::rel(0x8080_5E80) // Wm_ka_block_m
    } else if row == 6 && column == 2 {
        crate::platform::rel(0x8080_5E90) // Wm_ka_block_l
    } else {
        crate::platform::rel(0x8080_5DB0) // empty string
    };
    abi_call5!(0x8016_C890, effect, 0, position.as_ptr() as u32, 0, 0);

    abi_call1!(0x8007_F950, actor + DaObjKameck::OFFSET_BG_COLLISION);
    DaObjKameck::at(actor as usize).set_unk_1610(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_CA7C))));

    // observed: `bl 0x8006CED0` into `r1 + 0x18` first; the projection takes
    // that centre, not the bare `+0xAC` position.
    let mut centre = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call2!(0x8006_CED0, centre.as_mut_ptr() as u32, actor);
    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, centre.as_ptr() as u32);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x592,
        sample.as_ptr() as u32,
        0
    );
}

/// Releases the range object and zeroes the block's timer.
///
/// # Original
/// - Ghidra: `FUN_80711550` at `0x80711550` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80711550_FUN_80711550.c`
///
/// # Arguments
/// * `actor` - live block actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `0x8007F950(+0x5B0)` and `+0x1610 = 0.0`.
///
/// # Safety
/// `+0x5B0` must hold a live range object.
///
/// # Confidence
/// high - both calls/stores are literal.
pub unsafe fn da_obj_kameck_initialize_state_die(actor: usize) {
    abi_call1!(0x8007_F950, actor + DaObjKameck::OFFSET_BG_COLLISION);
    DaObjKameck::at(actor as usize).set_unk_1610(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_CA7C))));
}

/// Counts the block's timer down by `1/90` per frame and retires it at zero.
///
/// # Original
/// - Ghidra: `FUN_807116c0` at `0x807116C0` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807116c0_FUN_807116c0.c`
///
/// # Arguments
/// * `actor` - live block actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances the `+0x584` animation, refreshes the transform, clamps `+0x1610` at
/// `0.0` and switches to `0x8082F788` when it reaches zero.
///
/// # Safety
/// `actor`, its animation object and the class vtable must be live.
///
/// # Confidence
/// high - the `90` divisor (`0x808063BC`), the clamp and the state id are literal;
/// the transform helper `0x807103D0` is called by address.
pub unsafe fn da_obj_kameck_execute_state_brake(actor: usize) {
    vmethod0(actor + DaObjKameck::OFFSET_TEX_SRT_ANIM, 0x14);
    abi_call1!(crate::platform::rel(0x8071_03D0), actor);

    let zero = platform::read_f32(crate::platform::rel(0x807C_CA7C));
    // 0x80711710..0x80711728: the count goes through the `0x4330` double and
    // the bias at 0x807C_CA90, rounded to single by `fsubs`.
    let count = platform::read_i32(crate::platform::rel(0x8080_63BC)) as u32;
    let biased = f64::from_bits(0x4330_0000_0000_0000 | u64::from(count ^ 0x8000_0000));
    let frames = (biased - crate::game::bases::read_f64(crate::platform::rel(0x807C_CA90))) as f32;
    let step = platform::read_f32(crate::platform::rel(0x807C_CA78)) / frames;
    let mut timer = DaObjKameck::at(actor as usize).unk_1610() - step;
    // 0x80711738: `fcmpo zero, timer; bge` clamps unless `zero < timer`, so a
    // NaN or equal timer becomes the zero constant.
    if !(zero < timer) {
        timer = zero;
    }
    DaObjKameck::at(actor as usize).set_unk_1610(timer);

    if timer <= zero {
        let dispatch = actor_method(actor, 0xD4);
        abi_call2!(dispatch, actor as u32, crate::platform::rel(0x8082_F788u32));
    }
}

/// Posts the crossing message when the player moves through the actor's x.
///
/// Snapshots `this+0xAC`, runs `0x807103D0(this)` while `+0x694` is below the
/// word at `0x80805EA0`, and re-reads x. A crossing is
/// `(0.0 < reference && snapshot < current) || (reference < 0.0 && current <
/// snapshot)`, where `reference` is `[0x808063B0]`. With a crossing, a
/// `0x800B2EF0` value below `0.5` and the same `+0x694` gate, the virtual
/// `+0xD4` slot receives the `.bss` name `0x8082F788`.
///
/// # Original
/// - Ghidra: `FUN_80711590` at `0x80711590` (272 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80711590_FUN_80711590.c`
///
/// # Arguments
/// * `this` - actor: x `+0xAC`, gate `+0x694`, vtable `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x807103D0`, one `0x800B2EF0` and at most one virtual message call.
///
/// # Safety
/// `this` must be live, `[0x80805EA0]` must be a valid object and the vtable
/// slot `+0xD4` must be present.
///
/// # Confidence
/// medium - the comparison chain and all four thresholds are literal; the
/// message name's role is inferred from the `.bss` address.
pub unsafe fn da_obj_kameck_execute_state_die(this: usize) {
    let snapshot = DBaseActor::at(this as usize).pos().x();
    let gate = platform::read_i32(crate::platform::rel(0x8080_5EA0));
    if DaObjKameck::at(this as usize).unk_694() < gate {
        // observed: r3 still holds `this`; Ghidra prints no argument.
        abi_call1!(crate::platform::rel(0x8071_03D0), this);
    }

    let reference = platform::read_f32(crate::platform::rel(0x8080_63B0));
    let zero = platform::read_f32(crate::platform::rel(0x807C_CA7C));
    let current = DBaseActor::at(this as usize).pos().x();
    // observed 0x807115FC (`bc 4,0` skips when reference >= 0) then
    // 0x8071162C (`bc 4,1` exits unless snapshot > current):
    // (reference < 0 && snapshot < current) || (reference > 0 && snapshot > current).
    let crossed =
        (reference < zero && snapshot < current) || (zero < reference && current < snapshot);
    if crossed
        && call_f32_1(0x800B_2EF0, crate::platform::rel(0x8080_5EA0)) < platform::read_f32(crate::platform::rel(0x8080_63DC))
        && DaObjKameck::at(this as usize).unk_694() < platform::read_i32(crate::platform::rel(0x8080_5EA0))
    {
        let method = actor_method(this, 0xD4);
        abi_call2!(method, this as u32, crate::platform::rel(0x8082_F788u32));
    }
}

/// Per-frame world-map spawner.
///
/// When the actor is not in its "inactive" arm, it advances the skinned model
/// at `+0x7C0`, drifts the position by the `+0x6A4..+0x6AC` step on every third
/// timer tick, and either plays the mode's arrival animation or, once the timer
/// reaches the cap, retires every live spawn slot, replays the mode's enemy row
/// through the `0x80805EA0` records and its 10-entry bounds table, and finally
/// spawns the row's coin burst.
///
/// # Original
/// - Ghidra: `FUN_807108b0` at `0x807108B0` (2,468 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807108b0_FUN_807108b0.c`
///
/// # Arguments
/// * `this` - world-map actor; `+0x688` inactive bits, `+0x7B0` model state,
///   `+0x7C0` skinned model, `+0x1614` spawn timer, `+0x1610` timer ratio,
///   `+0x9FC` slot count, `+0xA00` emitter slots (stride `0x114`), `+0x15DC`
///   handle array, `+0x6A4..+0x6AC` per-step offset, `+0xAC..+0xB4` position.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the position, the slot ring, the scene spawn objects through
/// `0x80064610`, the emitter descriptors and the sound manager (`0x591`).
///
/// # Safety
/// `this` must be live, `+0x7B0`/`+0x7C0` must hold live sub-objects, and the
/// `0x80805EA0`/`0x808065A0` tables must be mapped.
///
/// # Confidence
/// medium - the arms, the slot ring, both spawn passes and every table index
/// are literal; `0x806601B0`, `0x8065E440`, `0x807103D0`, `0x800B2EF0` and
/// `0x800B2F50` are unclaimed helpers called with the registers shown, and the
/// `0x43300000` ladders are written as plain `u32 as f32` conversions.
pub unsafe fn da_obj_kameck_execute_state_change(this: usize) {
    let model = DaObjKameck::at(this as usize).unk_7b0() as usize;
    let sound = platform::read_u32(0x8042_9D60) as usize;
    // 0x80710914..0x8071092C: before the first call the original leaves the
    // size pair at `sp+0x28` and the two `0x4330` conversion words at
    // `sp+0xB8`/`sp+0xC0` in its frame.
    let sizes = crate::platform::GuestLocal::at_frame(0x28, [
        RecDaObjKameckUnk7b0::at(model).unk_8() as u32,
        RecDaObjKameckUnk7b0::at(model).unk_c() as u32,
    ]);
    let _ = sizes.as_ptr();
    let conv_hi_b8 = crate::platform::GuestLocal::at_frame(0xB8, 0x4330_0000u32);
    let _ = conv_hi_b8.as_ptr();
    let conv_hi_c0 = crate::platform::GuestLocal::at_frame(0xC0, 0x4330_0000u32);
    let _ = conv_hi_c0.as_ptr();

    let step = ptr_at((DaObjKameck::at(this).tex_srt_anim() as usize) + 0x14);
    abi_call1!(step, this + DaObjKameck::OFFSET_TEX_SRT_ANIM);
    abi_call1!(crate::platform::rel(0x8071_03D0), this);

    if DaObjKameck::at(this as usize).unk_688() & 4 != 0 {
        abi_call1!(0x8007_F950, this + DaObjKameck::OFFSET_BG_COLLISION);
        let anim = actor_method(this, 0xD4);
        abi_call2!(anim, this, crate::platform::rel(0x8082_F808u32));
        return;
    }

    let mut cap = crate::platform::GuestLocal::at_frame(0x8, platform::read_i32(crate::platform::rel(0x8080_63C0)));
    let ratio = call_u32x3_f32(
        crate::platform::rel(0x8066_01B0),
        (this + DaObjKameck::OFFSET_UNK_1614) as u32,
        crate::platform::rel(0x8080_5E38),
        ((cap.as_mut_ptr() as *mut i32)) as u32,
    );
    DaObjKameck::at(this as usize).set_unk_1610(ratio);

    // 0x8006CED0 fills a three-float vector at `sp+0xA8`.
    let mut matrix = crate::platform::GuestLocal::at_frame_unwritten(0xA8, [0u32; 3]);
    abi_call2!(0x8006_CED0, matrix.as_mut_ptr() as u32, this);
    let update = ptr_at((DaObjKameck::at(this).unk_7c0() as usize) + 0xB0);
    abi_call4!(update, this + DaObjKameck::OFFSET_UNK_7C0, matrix.as_ptr() as u32, 0, 0);

    let timer = DaObjKameck::at(this as usize).unk_1614();
    if timer < *cap {
        if timer % 3 == 0 {
            // observed: two independent random draws scaled by 4.0; the first
            // draw lands in `+0x6A8` and the second in `+0x6A4`.
            let first = call_f32_0(0x800B_2F50) * platform::read_f32(crate::platform::rel(0x8080_63C4));
            let second = call_f32_0(0x800B_2F50) * platform::read_f32(crate::platform::rel(0x8080_63C4));
            let zero = platform::read_f32(crate::platform::rel(0x807C_CA7C));
            // 0x80710A0C: the vector is also built at `sp+0x60`.
            let velocity = crate::platform::GuestLocal::at_frame(0x60, [second, first, zero]);
            let _ = velocity.as_ptr();
            DaObjKameck::at(this as usize).set_velocity_x(second);
            DaObjKameck::at(this as usize).set_velocity_y(first);
            DaObjKameck::at(this as usize).set_velocity_z(zero);
        }
        let z = DBaseActor::at(this as usize).pos().z() + DaObjKameck::at(this as usize).velocity_z();
        let y = DBaseActor::at(this as usize).pos().y() + DaObjKameck::at(this as usize).velocity_y();
        let x = DBaseActor::at(this as usize).pos().x() + DaObjKameck::at(this as usize).velocity_x();
        // 0x80710A44: the new position is also built at `sp+0x54`.
        let moved = crate::platform::GuestLocal::at_frame(0x54, [x, y, z]);
        let _ = moved.as_ptr();
        DBaseActor::at(this as usize).pos().set_x(x);
        DBaseActor::at(this as usize).pos().set_y(y);
        DBaseActor::at(this as usize).pos().set_z(z);
    }

    if platform::read_u32(crate::platform::rel(0x8082_F76C)) == 3 || platform::read_u32(crate::platform::rel(0x8082_F76C)) == 0 {
        let reset = ptr_at((DaObjKameck::at(this).unk_7c0() as usize) + 0x10);
        abi_call1!(reset, this + DaObjKameck::OFFSET_UNK_7C0);
        let anim = actor_method(this, 0xD4);
        abi_call2!(anim, this, crate::platform::rel(0x8082_F888u32));
        return;
    }
    if timer < *cap {
        return;
    }

    // Retire every live slot: the handle array is word-strided, the emitter
    // objects are `0x114`-byte records starting at `+0xA00`.
    let slots = DaObjKameck::at(this as usize).slot_count();
    for index in 0..slots as usize {
        platform::write_u32(this + DaObjKameck::OFFSET_UNK_15DC + index * 4, 0);
        let reset = ptr_at(ptr_at(this + DaObjKameck::OFFSET_UNK_A00 + index * 0x114) + 0x10);
        abi_call1!(reset, this + DaObjKameck::OFFSET_UNK_A00 + index * 0x114);
    }
    DaObjKameck::at(this as usize).set_slot_count(0);

    // Pick the mode's enemy row by the weighted table at `0x808063F0`.
    // 0x80710B08: the mode is read here, and only `>= 3` is rejected
    // (`cmpwi`/`bge`); a negative mode indexes before the table.
    let mode = RecDaObjKameckUnk7b0::at(DaObjKameck::at(this as usize).unk_7b0() as usize).unk_10();
    let mode_offset = (mode as u32).wrapping_mul(0x90) as usize;
    let mut row = 0usize;
    if mode < 3 {
        let row_count = platform::read_i32((crate::platform::rel(0x8080_63EC) + mode_offset) & 0xFFFF_FFFF);
        // observed: the draw takes the mode's table base in `r3`.
        let draw = call_f32_1(
            0x800B_2EF0,
            crate::platform::rel(0x8080_5EA0u32).wrapping_add(mode_offset as u32),
        );
        let mut accumulated = 0.0f32;
        let mut offset = 0usize;
        let limit = if row_count < 7 { row_count } else { 7 };
        for _ in 0..limit.max(0) {
            let base = (crate::platform::rel(0x8080_63F0) + mode_offset + offset) & 0xFFFF_FFFF;
            accumulated += RecDaObjKameckExecuteStateChangeBase::at(base).unk_10();
            if draw < accumulated {
                row = base;
                break;
            }
            offset += 0x14;
        }
    }

    if row != 0 {
        let count = RecDaObjKameckExecuteStateChangeRow::at(row).unk_0();
        if count > 0 {
            // observed: the original fills a 31-word stack permutation and
            // shuffles it with `0x800B2ED0`/`0x8065E440`.
            let mut order = crate::platform::GuestLocal::new( [0u32; 32]);
            for index in 0..count as usize {
                order[index] = index as u32;
            }
            let base_ptr = order.as_mut_ptr();
            for index in 0..count as usize {
                let swap = abi_call1!(0x800B_2ED0, count as u32) as usize;
                abi_call2!(
                    crate::platform::rel(0x8065_E440),
                    base_ptr.add(index) as u32,
                    base_ptr.add(swap) as u32
                );
            }

            let world_x = platform::read_f32(crate::platform::rel(0x8082_F760));
            let world_y = platform::read_f32(crate::platform::rel(0x8082_F764));
            let min_x = world_x + platform::read_f32(crate::platform::rel(0x8080_63C8));
            let max_x = world_x + platform::read_f32(crate::platform::rel(0x8080_63D0));
            let min_y = world_y + platform::read_f32(crate::platform::rel(0x8080_63CC));
            let max_y = world_y + platform::read_f32(crate::platform::rel(0x8080_63D4));
            let base_x = (RecDaObjKameckUnk7b0::at(model).unk_8() as u32);
            let base_y = (RecDaObjKameckUnk7b0::at(model).unk_c() as u32);

            for index in 0..count as usize {
                let id = platform::read_u16(row + RecDaObjKameckExecuteStateChangeRow::OFFSET_UNK_4 + index * 2) as i16;
                let mut span_x = base_x;
                let mut span_y = base_y;
                for entry in 0..10usize {
                    let record = crate::platform::rel(0x8080_65A0) + entry * 12;
                    if platform::read_u16(record) as i16 == id {
                        span_x = platform::read_u32(record + 4);
                        span_y = platform::read_u32(record + 8);
                        break;
                    }
                }

                // observed: the `0x43300000` ladders convert the four words to
                // float; the x step is 16 * (base_x / count) * (0.5 + order[i]).
                let offset_x = 16.0f32
                    * (base_x as f32 / count as f32)
                    * (0.5 + order[index] as f32);
                let offset_y = 16.0f32 * (0.5 * -(base_y.wrapping_add(span_y) as f32));
                // `addi r5,r1,0x90`: 0x80064610 keeps this slot's address in `0x80429D98`.
                let pos = crate::platform::GuestLocal::at_frame(0x90, [
                    DBaseActor::at(this as usize).pos().x() + offset_x,
                    DBaseActor::at(this as usize).pos().y() + offset_y,
                    DBaseActor::at(this as usize).pos().z(),
                ]);
                let half_x = 16.0f32 * (0.5 * span_x as f32);
                let half_y = 16.0f32 * (0.5 * span_y as f32);

                if min_x <= pos[0] - half_x
                    && pos[0] + half_x <= max_x
                    && min_y <= pos[1] - half_y
                    && pos[1] + half_y <= max_y
                {
                    let flags: u32 = match id {
                        0x51 => 2,
                        0x36 | 0x15C => 1,
                        0x3C => 0x0800_0008,
                        _ => 0,
                    };
                    let object = abi_call5!(
                        0x8006_4610,
                        id as u32,
                        flags,
                        pos.as_ptr() as u32,
                        0,
                        0
                    ) as usize;
                    let slot = DaObjKameck::at(this as usize).slot_count() as usize;
                    platform::write_u32(
                        this + slot * 4 + 0x15DC,
                        FBase::at(object).id(),
                    );
                    let emitter = this + slot * 0x114 + 0xA00;
                    let name: u32 = if id == 0x51 {
                        crate::platform::rel(0x8080_5E3C)
                    } else {
                        crate::platform::rel(0x8080_5E50)
                    };
                    let mut point = crate::platform::GuestLocal::new( [
                        DBaseActor::at(object).pos().x(),
                        DBaseActor::at(object).pos().y(),
                        platform::read_f32(crate::platform::rel(0x807C_CAA0)),
                    ]);
                    let emit = ptr_at(ptr_at(emitter) + 0xA0);
                    abi_call6!(
                        emit,
                        emitter,
                        name,
                        0,
                        point.as_mut_ptr() as u32,
                        0,
                        0
                    );
                    DaObjKameck::at(this as usize).set_unk_1608(-1);
                    DaObjKameck::at(this as usize).set_slot_count(slot as i32 + 1);

                    if id == 0x85 && DBaseActor::at(object).unk_5ec() < 0 {
                        DBaseActor::at(object).set_unk_5ec(platform::read_u32(crate::platform::rel(0x80B2_B878)) as i32);
                        call_f32_u32x2(
                            0x8016_62F0,
                            platform::read_f32(crate::platform::rel(0x807C_CA7C)),
                            (object + DBaseActor::OFFSET_UNK_5C0) as u32,
                            0,
                        );
                        let switch = actor_method(object, 0xD4);
                        abi_call2!(switch, object, crate::platform::rel(0x80B6_FB68u32));
                    }
                }
            }

            let coins = RecDaObjKameckExecuteStateChangeRow::at(row).unk_c();
            if coins > 0 {
                // `addi r5,r1,0x78`: 0x80064610 keeps this slot's address in `0x80429D98`.
                let coin_pos = crate::platform::GuestLocal::at_frame(0x78, [
                    DBaseActor::at(this as usize).pos().x() + 8.0 * base_x as f32,
                    DBaseActor::at(this as usize).pos().y()
                        + 8.0 * -(base_y.wrapping_add(1) as f32),
                    DBaseActor::at(this as usize).pos().z() + platform::read_f32(crate::platform::rel(0x807C_CAB0)),
                ]);
                let half = 8.0f32;
                if min_x <= coin_pos[0] - half
                    && coin_pos[0] + half <= max_x
                    && min_y <= coin_pos[1] - half
                    && coin_pos[1] + half <= max_y
                {
                    for index in 0..coins {
                        let object = abi_call5!(
                            0x8006_4610,
                            0x191,
                            (index as u32) << 4 | 0xC,
                            coin_pos.as_ptr() as u32,
                            0,
                            DActor::at(this as usize).layer() as u32
                        ) as usize;
                        let slot = DaObjKameck::at(this as usize).slot_count() as usize;
                        platform::write_u32(
                            this + slot * 4 + 0x15DC,
                            FBase::at(object).id(),
                        );
                        let emitter = this + slot * 0x114 + 0xA00;
                        let mut point = crate::platform::GuestLocal::new( [
                            DBaseActor::at(object).pos().x(),
                            DBaseActor::at(object).pos().y(),
                            platform::read_f32(crate::platform::rel(0x807C_CAA0)),
                        ]);
                        let emit = ptr_at(ptr_at(emitter) + 0xA0);
                        abi_call6!(
                            emit,
                            emitter,
                            crate::platform::rel(0x8080_5E64u32),
                            0,
                            point.as_mut_ptr() as u32,
                            0,
                            0
                        );
                        DaObjKameck::at(this as usize).set_slot_count(slot as i32 + 1);
                    }
                }
            }
        }
    }

    abi_call1!(0x8007_F950, this + DaObjKameck::OFFSET_BG_COLLISION);
    let mut world_matrix = crate::platform::GuestLocal::new( [0u32; 32]);
    abi_call2!(0x8006_CED0, world_matrix.as_mut_ptr() as u32, this);
    let mut copy = crate::platform::GuestLocal::new( [0u32; 32]);
    abi_call2!(
        0x8006_A4B0,
        copy.as_mut_ptr() as u32,
        world_matrix.as_ptr() as u32
    );
    abi_call4!(0x8019_8C30, sound, 0x591, copy.as_ptr() as u32, 0);
    let anim = actor_method(this, 0xD4);
    abi_call2!(anim, this, crate::platform::rel(0x8082_F848u32));
}


/// Constructs the unnamed `0x1620`-byte `boss_kameck_block` actor.
///
/// # Original
/// `FUN_8070F270`, `0x8070F270`, 256 bytes,
/// `work/ghidra/rel-d_basesNP/export/8070f270_FUN_8070f270.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Installs vtable `0x80806630`, the accessor `+0x524`, three animation
/// blocks and three callback tables.
///
/// # Safety
/// The heap and the base actor constructor `0x80094E80` must be ready.
///
/// # Confidence
/// high - the three callback-table geometries and all offsets are explicit.
pub unsafe fn da_obj_kameck_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x1620) as usize;
    if actor != 0 {
        // observed: this constructor uses the 0x80094E80 base instead of
        // 0x80066FC0.
        platform::call1(0x8009_4E80, actor as u32);
        platform::write_u32(actor + DaObjKameck::OFFSET_VPTR, crate::platform::rel(0x8080_6630));
        abi_call1!(0x8006_9020, actor + DaObjKameck::OFFSET_ALLOCATOR_524);
        DaObjKameck::at(actor).set_res_file(0);
        abi_call1!(0x8016_9CD0, actor + DaObjKameck::OFFSET_MODEL);

        DaObjKameck::at(actor).set_tex_srt_anim(0x8032_95D8);
        DaObjKameck::at(actor).set_unk_588(0);
        DaObjKameck::at(actor).set_unk_58c(0);
        abi_call1!(0x8016_A5E0, actor + DaObjKameck::OFFSET_ALLOCATOR_590);
        DaObjKameck::at(actor).set_tex_srt_anim(0x8032_9578);
        DaObjKameck::at(actor).set_unk_5ac(0);

        abi_call1!(0x8007_F7A0, actor + DaObjKameck::OFFSET_BG_COLLISION);

        abi_call5!(
            0x802D_C9A0,
            actor + DaObjKameck::OFFSET_UNK_7C0,
            crate::platform::rel(0x8064_1E10u32),
            crate::platform::rel(0x8064_1E50u32),
            0x114,
            1
        );
        abi_call5!(
            0x802D_C9A0,
            actor + DaObjKameck::OFFSET_UNK_8D4,
            crate::platform::rel(0x8060_F590u32),
            crate::platform::rel(0x8060_C0F0u32),
            0x128,
            1
        );
        abi_call5!(
            0x802D_C9A0,
            actor + DaObjKameck::OFFSET_UNK_A00,
            crate::platform::rel(0x8064_1E10u32),
            crate::platform::rel(0x8064_1E50u32),
            0x114,
            0xB
        );
    }
    actor
}

/// Loads `g3d/boss_kameck_block.brres` and selects the `S`/`M`/`L` pane.
///
/// # Original
/// `FUN_8070F630`, `0x8070F630`, 400 bytes,
/// `work/ghidra/rel-d_basesNP/export/8070f630_FUN_8070f630.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - Kamek block object from [`da_obj_kameck_c_class_init`]; accessor `+0x524`,
///   resource `+0x540`, model `+0x544`, magic `+0x584`, size record `+0x7B0`,
///   `mt` byte `+0x160C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the pair `(2,1)/(4,2)/(6,2)` from the size record to choose
/// `boss_kameck_block_S/M/L`, binds the model and `magic_boss_kameck_block`,
/// then copies the `mt_boss_kameck_block` byte.
///
/// # Safety
/// `actor` and the size record at `+0x7B0` must be live.
///
/// # Confidence
/// high - all four names and the selection table are explicit.
pub unsafe fn load_block_model_8070f630(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaObjKameck::OFFSET_ALLOCATOR_524,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_5D60u32),
        crate::platform::rel(0x8080_5D44u32)
    );
    DaObjKameck::at(actor as usize).set_res_file(resource);

    let size_record = DaObjKameck::at(actor as usize).unk_7b0() as usize;
    let first = RecDaObjKameckUnk7b0::at(size_record).unk_8();
    let second = RecDaObjKameckUnk7b0::at(size_record).unk_c();
    // Locals sit at the original's own slots: the size pair at `sp+0x18`
    // (0x8070F6A0), the model at `+0x14` and `+0x10`, then `+0xC` and `+0x8`.
    let sizes = crate::platform::GuestLocal::at_frame(0x18, [first, second]);
    let _ = sizes.as_ptr();
    let pane = if first == 2 && second == 1 {
        crate::platform::rel(0x8080_5D74u32)
    } else if first == 4 && second == 2 {
        crate::platform::rel(0x8080_5D88u32)
    } else if first == 6 && second == 2 {
        crate::platform::rel(0x8080_5D9Cu32)
    } else {
        crate::platform::rel(0x8080_5DB0u32)
    };

    let model = abi_call2!(0x8023_9E30, actor + DaObjKameck::OFFSET_RES_FILE, pane);
    let mut model_slot = crate::platform::GuestLocal::at_frame(0x14, [model]);
    let _ = model_slot.as_ptr();
    let mut model_binding = crate::platform::GuestLocal::at_frame(0x10, [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaObjKameck::OFFSET_MODEL,
        model_binding.as_mut_ptr() as u32,
        actor + DaObjKameck::OFFSET_ALLOCATOR_524,
        0x324,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaObjKameck::OFFSET_MODEL);

    let magic = abi_call2!(0x8023_A270, actor + DaObjKameck::OFFSET_RES_FILE, crate::platform::rel(0x8080_5DB8u32));
    let mut magic_source = crate::platform::GuestLocal::at_frame(0x8, [magic]);
    let _ = magic_source.as_ptr();
    let mut magic_model = crate::platform::GuestLocal::at_frame(0xC, [model_slot[0]]);
    abi_call6!(
        0x8016_7420,
        actor + DaObjKameck::OFFSET_TEX_SRT_ANIM,
        magic_model.as_mut_ptr() as u32,
        magic_source.as_mut_ptr() as u32,
        actor + DaObjKameck::OFFSET_ALLOCATOR_524,
        0,
        1
    );

    let entry = abi_call2!(0x8023_B760, model_slot.as_mut_ptr() as u32, crate::platform::rel(0x8080_5DD0u32));
    DaObjKameck::at(actor as usize).set_unk_160c(RecResultOf8023b760ObjKameck::at(entry as usize).unk_c());
    abi_call1!(0x8006_90E0, actor + DaObjKameck::OFFSET_ALLOCATOR_524);
}

// ---------------------------------------------------------------------------
// `magic_boss_kameck_block` boss-block actor (0x80710120..0x807128A0)
// ---------------------------------------------------------------------------
//
// The family is pinned by the resource names in its own exports:
// `magic_boss_kameck_block` (a pane of the loaded model),
// `boss_kameck_block_S`/`_M`/`_L` (the three block models) and the
// `Wm_ka_change_s`/`_m`/`_l` and `Wm_ka_block_s`/`_m`/`_l` effects. `+0x694`
// holds the variant byte (copied from the spawn word at `+0x04` by
// `0x8070F370`), `+0x7B0` points at the selected 0x14-byte record of the table
// based at `0x80805EA4` (29 entries, count at `0x80805EA0`), `+0x1610` is a
// timer and `+0x1614` a counter. The four state descriptors (`0x8082F788`,
// `0x8082F7C8`, `0x8082F808`, `0x8082F848`) live in the REL's BSS and are
// registered elsewhere, so their names stay `// unknown:`.

/// Range callback: switches the block to `0x8082F7C8` on a completed `0xD4`
/// event, or to `0x8082F808` on a `0x51` event.
///
/// # Original
/// - Ghidra: `FUN_80710120` at `0x80710120` (208 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80710120_FUN_80710120.c`
///
/// # Arguments
/// * `actor` - owner of the range object created at `+0x5B0` by `0x8070F370`.
/// * `event` - callback record; the halfword at `+0x08` is the event id.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two virtual calls on the `+0x394` interface (slots `+0x28` and `+0x14`) and at
/// most one state switch through the class vtable at `+0x60`, slot `+0xD4`.
///
/// # Safety
/// `actor`, `event` and both vtables must be live.
///
/// # Confidence
/// high - both id tests, the two state ids and the mode-word test are literal.
pub unsafe fn switch_block_state_80710120(actor: usize, event: usize) {
    let id = platform::read_u16(event + 8);
    if id == 0xD4 && actor_state_is(actor, crate::platform::rel(0x8082_F788)) && platform::read_i32(crate::platform::rel(0x8082_F76C)) == 2 {
        // observed: the class vtable hangs off +0x60 while `this` is the actor.
        let dispatch = actor_method(actor, 0xD4);
        abi_call2!(dispatch, actor as u32, crate::platform::rel(0x8082_F7C8u32));
        return;
    }
    if id == 0x51 {
        let dispatch = actor_method(actor, 0xD4);
        abi_call2!(dispatch, actor as u32, crate::platform::rel(0x8082_F808u32));
    }
}

/// Range callback: the `0xD4`-only variant of [`switch_block_state_80710120`].
///
/// It performs the same state query and the same switch to `0x8082F7C8`, but has
/// no `0x51` branch and no early return, so the caller continues normally.
///
/// # Original
/// - Ghidra: `FUN_807101f0` at `0x807101F0` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807101f0_FUN_807101f0.c`
///
/// # Arguments
/// * `actor` - owner of the range object created at `+0x5B0`.
/// * `event` - callback record; the halfword at `+0x08` is the event id.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same two interface queries as [`switch_block_state_80710120`] and an optional switch through
/// the `+0x60` class vtable slot `+0xD4`.
///
/// # Safety
/// `actor`, `event` and both vtables must be live.
///
/// # Confidence
/// high - the body is the first half of [`switch_block_state_80710120`] word for word.
pub unsafe fn switch_block_state_807101f0(actor: usize, event: usize) {
    if platform::read_u16(event + 8) == 0xD4
        && actor_state_is(actor, crate::platform::rel(0x8082_F788))
        && platform::read_i32(crate::platform::rel(0x8082_F76C)) == 2
    {
        let dispatch = actor_method(actor, 0xD4);
        abi_call2!(dispatch, actor as u32, crate::platform::rel(0x8082_F7C8u32));
    }
}

/// Range callback: the `0xD4` transition plus the leave/enter hand-off to
/// `0x80056370`.
///
/// After the shared state query, the callback tests the record's kind byte at
/// `+0x38C`. For kind `1` it compares the frame value `0x808063B0` with the
/// constant `0x807CCA7C` (0.0) and either reports id `5` (record crossing the
/// value, `phase == 0`) or id `6` (`phase == 1`).
///
/// # Original
/// - Ghidra: `FUN_80710290` at `0x80710290` (292 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80710290_FUN_80710290.c`
///
/// # Arguments
/// * `actor` - owner of the range object created at `+0x5B0`.
/// * `event` - callback record; halfword `+0x08` is the event id, byte `+0x38C`
///   the kind (`1` = player-like).
/// * `phase` - callback phase word; the C tests it for `0` and `1`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// The shared interface queries, an optional state switch, and one call to
/// `0x80056370(record, actor, 5|6)`.
///
/// # Safety
/// `actor`, `event` and both vtables must be live.
///
/// # Confidence
/// medium - every test and call is literal; the role of `0x808063B0` (a per-frame
/// value compared as a float) and of ids `5`/`6` is `// unknown:`.
pub unsafe fn handle_range_event_80710290(actor: usize, event: usize, phase: u32) {
    if Rec80710290Event::at(event).unk_8() == 0xD4
        && actor_state_is(actor, crate::platform::rel(0x8082_F788))
        && platform::read_i32(crate::platform::rel(0x8082_F76C)) == 2
    {
        let dispatch = actor_method(actor, 0xD4);
        abi_call2!(dispatch, actor as u32, crate::platform::rel(0x8082_F7C8u32));
        return;
    }

    if Rec80710290Event::at(event).unk_38c() == 1 {
        let frame = platform::read_f32(crate::platform::rel(0x8080_63B0));
        let zero = platform::read_f32(crate::platform::rel(0x807C_CA7C));
        if zero <= frame || phase != 0 {
            if zero < frame && phase == 1 {
                abi_call3!(0x8005_6370, event, actor, 6);
            }
        } else {
            abi_call3!(0x8005_6370, event, actor, 5);
        }
    }
}

/// Releases a block object's base state and optionally frees its storage.
///
/// # Original
/// - Ghidra: `FUN_80711d10` at `0x80711D10` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80711d10_FUN_80711d10.c`
///
/// # Arguments
/// * `state` - object base; null is accepted and returned unchanged.
/// * `free` - positive when the caller wants the storage released.
///
/// # Returns
/// `state`, matching the C's `return param_1`.
///
/// # Side effects
/// Runs `0x8015F800(state, 0)` and then, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or live and `free` must describe its allocator.
///
/// # Confidence
/// high - the null/free guards and both calls are literal.
pub unsafe fn destroy_state_object_80711d10(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Sweeps the object slots of the world-map witchcraft emitter.
///
/// The body resets the interface at `+0x394`, refreshes the `+0x5B0` sub-object,
/// then walks the `+0x9FC` slot ring. A slot is dropped when its object is gone,
/// despawned, in state 1, name-matched, held by an active player or when the
/// `+0x1608` frame counter reached 300; otherwise the object's position is fed to
/// the slot's render node. Once the ring is drained it ages the `+0x694` counter
/// and, when `+0x1610` is positive and the runtime name matches, emits a burst
/// through the `+0x8D4` emitter.
///
/// # Original
/// - Ghidra: `FUN_8070fab0` at `0x8070FAB0` (912 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070fab0_FUN_8070fab0.c`
///
/// # Arguments
/// * `this` - owner; interface `+0x394`, sub-object `+0x5B0`, idle counter
///   `+0x694`, slot count `+0x9FC`, nodes `+0xA00` (stride `0x114`), handles
///   `+0x15DC`, frame counters `+0x1608`/`+0x1614`, intensity `+0x1610`,
///   emitter `+0x8D4`, extents `+0xB4`/`+0x318`/`+0x31C`.
///
/// # Returns
/// `1`. The export's `void` is the `__savegprlr_18` artefact.
///
/// # Side effects
/// Clears killed slot handles, calls each node's release slot `+0x10` and submit
/// slot `+0xB0`, and emits two records plus an intensity write on the emitter.
///
/// # Safety
/// `this` must be live with a valid `+0x394` interface and `+0x8D4` emitter; every
/// stored handle must resolve through `0x80162D00`.
///
/// # Confidence
/// medium - the sweep, all six kill tests and both emitted vectors are literal;
/// `0x8070FE40`, `0x8006CED0` and the two name strings are unclaimed, and the two
/// names are runtime-built BSS (`0x80358004`, `0x8082F788`) that read as zero in
/// the shipped image.
pub unsafe fn update_tracked_object_slots_8070fab0(this: usize) -> u32 {
    // observed: interface reset, one-argument virtual call on this+0x394.
    let interface = this + DActorMultiState::OFFSET_STATE_MGR;
    abi_call1!(ptr_at(platform::read_u32(interface) as usize + 0x10), interface);
    abi_call1!(0x8007_FDA0, this + DaObjKameck::OFFSET_BG_COLLISION);

    let mut handle_address = this; // advances by 4 per slot
    let mut node = this + DaObjKameck::OFFSET_UNK_A00; // advances by 0x114 per slot
    let mut index = 0i32;
    loop {
        if DaObjKameck::at(this as usize).slot_count() <= index {
            // observed: ring drained - idle counter, then the burst.
            if DaObjKameck::at(this as usize).unk_694() < platform::read_i32(crate::platform::rel(0x8080_5EA0)) {
                abi_call1!(crate::platform::rel(0x8070_FE40), this);
            }
            if platform::read_f32(crate::platform::rel(0x807C_CA7C)) < DaObjKameck::at(this as usize).unk_1610() {
                let interface = this + DActorMultiState::OFFSET_STATE_MGR;
                let list = abi_call1!(
                    ptr_at(platform::read_u32(interface) as usize + 0x28),
                    interface
                ) as usize;
                // observed: `0x8082F788` is this REL's BSS and reads as zero.
                if abi_call2!(ptr_at(ptr_at(list) + 0x14), list, crate::platform::rel(0x8082_F788u32)) != 0 {
                    let mut first = crate::platform::GuestLocal::new( [0.0f32; 3]);
                    abi_call2!(0x8006_CED0, first.as_mut_ptr() as u32, this);
                    let mut second = crate::platform::GuestLocal::new( [0.0f32; 3]);
                    abi_call2!(0x8006_CED0, second.as_mut_ptr() as u32, this);
                    let mut point = crate::platform::GuestLocal::new( [
                        first[0],
                        second[1],
                        0.5 * DBaseActor::at(this as usize).pos().z(),
                    ]);
                    let emitter = this + DaObjKameck::OFFSET_UNK_8D4;
                    abi_call6!(
                        ptr_at(platform::read_u32(emitter) as usize + 0xA0),
                        emitter,
                        crate::platform::rel(0x8080_5DF4u32), // "Wm_ob_witchcraft"
                        0u32,
                        point.as_mut_ptr() as u32,
                        0u32,
                        0u32
                    );
                    // observed: the position record is { 0.5*x, 0.5*y, 1.0 }.
                    let position = crate::platform::GuestLocal::new( [
                        0.5 * DActor::at(this as usize).visible_size().x(),
                        0.5 * DActor::at(this as usize).visible_size().y(),
                        platform::read_f32(crate::platform::rel(0x807C_CA78)), // 1.0
                    ]);
                    abi_call4!(
                        ptr_at(platform::read_u32(emitter) as usize + 0x74),
                        emitter,
                        position.as_ptr() as u32,
                        0u32,
                        3u32
                    );
                    call_f32_u32x2(
                        ptr_at(platform::read_u32(emitter) as usize + 0x2C),
                        0.018 * DaObjKameck::at(this as usize).unk_1610(),
                        emitter as u32,
                        3u32,
                    );
                }
            }
            DaObjKameck::at(this as usize).set_unk_1614(DaObjKameck::at(this as usize).unk_1614() + 1);
            DaObjKameck::at(this as usize).set_unk_1608(DaObjKameck::at(this as usize).unk_1608() + 1);
            return 1;
        }

        let handle = Rec8070fab0HandleAddress::at(handle_address).unk_15dc();
        if handle != 0 {
            let object = abi_call1!(0x8016_2D00, handle) as usize;
            let mut kill = object == 0
                || abi_call1!(0x8007_0CB0, object + DActor::OFFSET_BC) != 0
                || DActor::at(object).unk_36c() == 1;
            if !kill && DActor::at(object).kind() == 3 {
                let object_interface = object + 0x394;
                let list = abi_call1!(
                    ptr_at(platform::read_u32(object_interface) as usize + 0x28),
                    object_interface
                ) as usize;
                // observed: `0x80358004` is main.dol BSS and reads as zero.
                if abi_call2!(ptr_at(ptr_at(list) + 0x14), list, 0x8035_8004u32) != 0 {
                    kill = true;
                }
            }
            if !kill {
                // observed: four player slots, gated by the mask at 0x80429CA8.
                let mut held = false;
                for player in 0..4usize {
                    if platform::read_u8(0x8042_9CA8) as u32 & (1u32 << player) == 0 {
                        continue;
                    }
                    let actor = abi_call1!(0x8005_F900, player) as usize;
                    let vtable = platform::read_u32(actor + DActor::OFFSET_VPTR) as usize;
                    if (abi_call1!(ptr_at(vtable + 0x3C8), actor) != 0
                        || abi_call1!(ptr_at(vtable + 0x3CC), actor) != 0)
                        && Rec8070fab0HandleAddress::at(handle_address).unk_15dc()
                            == DActor::at(actor).unk_2a78()
                    {
                        held = true;
                        break;
                    }
                }
                if held {
                    kill = true;
                } else if DaObjKameck::at(this as usize).unk_1608()
                    < platform::read_i32(crate::platform::rel(0x8080_6618))
                {
                    // observed: node submit with the object's position.
                    abi_call4!(
                        ptr_at(platform::read_u32(node) as usize + 0xB0),
                        node,
                        object + DBaseActor::OFFSET_POS,
                        0u32,
                        0u32
                    );
                } else {
                    kill = true;
                }
            }
            if kill {
                Rec8070fab0HandleAddress::at(handle_address).set_unk_15dc(0);
                abi_call1!(ptr_at(platform::read_u32(node) as usize + 0x10), node);
            }
        }

        handle_address += 4;
        node += 0x114;
        index += 1;
    }
}

/// Places one `boss_kameck_block` from the arena placement table.
///
/// Vtable slot 0 of the block class. The byte `+0x04` selects one 20-byte
/// record of `0x80805EA0` (whose first word is the record count, 29); the
/// record pointer is published at `+0x7B0` and `0x8070F630` snaps the block to
/// it. The body zeroes the three yaw halves, sets the three scale words to
/// `1.0`, derives two extents from the record's `+0x0C`/`+0x10` words (scaled
/// by `16.0`, and halved then scaled by `16.0` for the render extents),
/// installs the three-callback animator (or a null one for the hidden
/// index-29 block) and finishes by binding a BSS model workspace through
/// vtable slot `+0xD4`.
///
/// # Original
/// - Ghidra: `FUN_8070f370` at `0x8070F370` (692 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070f370_FUN_8070f370.c`
///
/// # Arguments
/// * `this` - the block; index source `+0x04`, yaw halves `+0x100`, position
///   `+0xAC`, extents `+0xD0`/`+0x318`, animator `+0x5B0`, flags `+0x680`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Copies the placement record pointer, writes eleven floats and four words,
/// installs an animator over `+0x5B0` and calls vtable slot `+0xD4`.
///
/// # Safety
/// `this` must be a live block whose `+0x60` vtable is valid; the record
/// pointer only leaves the table when the index is below the count.
///
/// # Confidence
/// high - the count guard, the record stride and both record fields, the four
/// animator callbacks and both BSS workspace addresses are literal. `observed:`
/// the extent halves are `0.5` at `0x807CCA88` then `16.0` at `0x807CCA84` (the
/// wave-150 prose had those two swapped).
pub unsafe fn place_block_8070f370(this: usize) -> u32 {
    /// Placement table: `[0] = count (29)`, records at `+4`, stride 20.
    const PLACEMENT_TABLE: usize = 0x8080_5EA0;

    let index = FBase::at(this as usize).params() & 0xFF;
    let count = platform::read_u32(crate::platform::rel(PLACEMENT_TABLE));
    DaObjKameck::at(this as usize).set_unk_694((index) as i32);
    let record = crate::platform::rel(PLACEMENT_TABLE) + 4 + index as usize * 20;
    DaObjKameck::at(this as usize).set_unk_7b0(record as u32);
    if index < count {
        platform::in_frame(crate::platform::rel(0x8070_F630u32), || load_block_model_8070f630(this));
    }

    let one = platform::read_f32(crate::platform::rel(0x807C_CA78)); // 1.0
    DBaseActor::at(this as usize).angle().set_x((0) as i16);
    DBaseActor::at(this as usize).angle().set_y((0) as i16);
    DBaseActor::at(this as usize).angle().set_z((0) as i16);
    DBaseActor::at(this as usize).scale().set_x(one);
    DBaseActor::at(this as usize).scale().set_y(one);
    DBaseActor::at(this as usize).scale().set_z(one);

    // Record words `+0x0C` and `+0x10`, read through the published pointer.
    let (a, b) = if index < count {
        let rec = DaObjKameck::at(this as usize).unk_7b0() as usize;
        (
            (RecDaObjKameckUnk7b0::at(rec).unk_8() as u32),
            (RecDaObjKameckUnk7b0::at(rec).unk_c() as u32),
        )
    } else {
        (0, 0)
    };

    let zero = platform::read_f32(crate::platform::rel(0x807C_CA7C)); // 0.0
    let z = platform::read_f32(crate::platform::rel(0x807C_CA80)); // -256.0
    let sixteen = platform::read_f32(crate::platform::rel(0x807C_CA84)); // 16.0
    let half = platform::read_f32(crate::platform::rel(0x807C_CA88)); // 0.5
    DBaseActor::at(this as usize).pos().set_x(zero);
    DBaseActor::at(this as usize).pos().set_y(zero);
    DBaseActor::at(this as usize).pos().set_z(z);
    // observed: `(a * 0.5) * 16.0`, i.e. `a * 8.0`, for the render extents.
    DBaseActor::at(this as usize).center_offset().set_x((a as f32 * half) * sixteen);
    DBaseActor::at(this as usize).center_offset().set_y((count as f32 * half) * sixteen);
    DBaseActor::at(this as usize).center_offset().set_z(zero);
    DBaseActor::at(this as usize).speed().set_x(zero);
    DBaseActor::at(this as usize).speed().set_y(zero);
    DBaseActor::at(this as usize).speed().set_z(zero);

    let variant = DActor::at(this as usize).layer() as u32;
    if index < count {
        call_f64x4_u32x8(
            0x8007_FA40,
            0.0,
            0.0,
            (a as f32 * sixteen) as f64,
            (count as f32 * sixteen) as f64,
            (this + DaObjKameck::OFFSET_BG_COLLISION) as u32,
            this as u32,
            crate::platform::rel(0x8071_0120),
            crate::platform::rel(0x8071_01F0),
            crate::platform::rel(0x8071_0290),
            3,
            variant,
            0,
        );
        DaObjKameck::at(this as usize).set_unk_5fc(0);
        DaObjKameck::at(this as usize).set_unk_680(DaObjKameck::at(this as usize).unk_680() | 0x20);
        DaObjKameck::at(this as usize).set_unk_600(0);
        DaObjKameck::at(this as usize).set_unk_604(crate::platform::rel(0x8071_03C0));
        abi_call1!(0x8007_F900, this + DaObjKameck::OFFSET_BG_COLLISION);
    } else {
        call_f64x4_u32x8(
            0x8007_FA40,
            0.0,
            0.0,
            0.0,
            0.0,
            (this + DaObjKameck::OFFSET_BG_COLLISION) as u32,
            this as u32,
            0,
            0,
            0,
            3,
            variant,
            0,
        );
    }

    DActor::at(this as usize).visible_offset().set_x(DBaseActor::at(this as usize).center_offset().x());
    DActor::at(this as usize).visible_offset().set_y(DBaseActor::at(this as usize).center_offset().y());
    DActor::at(this as usize).visible_size().set_x(a as f32 * sixteen);
    DActor::at(this as usize).visible_size().set_y(-(count as f32 * sixteen));
    DaObjKameck::at(this as usize).set_unk_1610(zero);

    // 0x8082F788 / 0x8082F848 are BSS model workspaces, not ROM data.
    let workspace = if index < count {
        crate::platform::rel(0x8082_F788u32)
    } else {
        crate::platform::rel(0x8082_F848u32)
    };
    actor_method1(this, 0xD4, workspace);
    1
}

/// Rebuilds the emitter transform and uploads its two scale-driven values.
///
/// Samples the placement position with `0x8006CED0`, rotates it by the angles
/// `+0x100..+0x104` with `0x80064AF0`, builds the matrix at `+0x7C`, attaches
/// it to the model at `+0x544` with the unit scale, then patches channel `2` of
/// the model from `+0x1610 * 127` and channel `3` from `[0x8082F770] * 255`.
///
/// # Original
/// - Ghidra: `FUN_8070fe40` at `0x8070_FE40` (460 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070fe40_FUN_8070fe40.c`
///
/// # Arguments
/// * `this` - witchcraft emitter owner; matrix `+0x7C`, angles
///   `+0x100..+0x104`, model `+0x544`, channel byte `+0x160C`, intensity
///   `+0x1610`, position source `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the matrix, the three Euler angles and the model transform, and
/// rewrites the low byte of the channel-`2`/`3` records of `+0x544`.
///
/// # Safety
/// `this` and the model object must be live; the `+0x160C` byte must be a
/// valid animation channel index.
///
/// # Confidence
/// high - every call, offset and constant is literal; the export's
/// `ldexpf`/`unaff_GQR0` text is the compiler's GQR0 float-save bracket. The
/// value sources are read out of the REL: `0x807CCA78 = 1.0`,
/// `0x80806628 = 127`, `0x80806629 = 255`, and `0x807CCA98 = 2^52` is the
/// unsigned `u8 -> f32` magic. `0x8082F770` is this image's BSS, so its `f32`
/// is read at runtime.
pub unsafe fn update_model_transform_and_color_8070fe40(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call2!(0x8006_CED0, position.as_mut_ptr() as u32, this);
    // observed: `lha`/`sth` copies the three halfwords verbatim.
    let mut angles = crate::platform::GuestLocal::new( [
        (DBaseActor::at(this as usize).angle().x() as u16),
        (DBaseActor::at(this as usize).angle().y() as u16),
        (DBaseActor::at(this as usize).angle().z() as u16),
    ]);
    // unknown: 0x80064AF0 adjusts the position/rotation pair for one sample.
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (this + DBaseActor::OFFSET_MATRIX) as u32,
    );

    // observed: each setter receives a pointer to one halfword copy, Y first.
    let mut angle_y = crate::platform::GuestLocal::new( [angles[1]]);
    abi_call2!(0x8016_EDD0, this + DBaseActor::OFFSET_MATRIX, angle_y.as_mut_ptr() as u32);
    let mut angle_x = crate::platform::GuestLocal::new( [angles[0]]);
    abi_call2!(0x8016_ECB0, this + DBaseActor::OFFSET_MATRIX, angle_x.as_mut_ptr() as u32);
    let mut angle_z = crate::platform::GuestLocal::new( [angles[2]]);
    abi_call2!(0x8016_EEF0, this + DBaseActor::OFFSET_MATRIX, angle_z.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, this + DaObjKameck::OFFSET_MODEL, this + DBaseActor::OFFSET_MATRIX);
    let ones = crate::platform::GuestLocal::new( [platform::read_f32(crate::platform::rel(0x807C_CA78)); 3]);
    abi_call2!(0x8016_A150, this + DaObjKameck::OFFSET_MODEL, ones.as_ptr() as u32);

    let index = DaObjKameck::at(this as usize).unk_160c() as u32;

    // observed: `0x8000D5B0(&word, model, index, 2)` fills the word, the
    // `fctiwz` result replaces its last byte, and the patched copy is passed on.
    let mut record = crate::platform::GuestLocal::<u32>::new( 0u32);
    abi_call4!(
        0x8000_D5B0,
        (record.as_mut_ptr() as *mut u32) as u32,
        this + DaObjKameck::OFFSET_MODEL,
        index,
        2
    );
    let scaled = (DaObjKameck::at(this as usize).unk_1610()
        * platform::read_u8(crate::platform::rel(0x8080_6628)) as f32) as i32;
    let patched = crate::platform::GuestLocal::new( (*record & 0xFFFF_FF00) | scaled as u8 as u32);
    abi_call5!(
        0x8016_8880,
        this + DaObjKameck::OFFSET_MODEL,
        index,
        2,
        (patched.as_ptr() as *const u32) as u32,
        0
    );

    let mut record = crate::platform::GuestLocal::<u32>::new( 0u32);
    abi_call4!(
        0x8000_D5B0,
        (record.as_mut_ptr() as *mut u32) as u32,
        this + DaObjKameck::OFFSET_MODEL,
        index,
        3
    );
    let scaled = (platform::read_f32(crate::platform::rel(0x8082_F770))
        * platform::read_u8(crate::platform::rel(0x8080_6629)) as f32) as i32;
    let patched = crate::platform::GuestLocal::new( (*record & 0xFFFF_FF00) | scaled as u8 as u32);
    abi_call5!(
        0x8016_8880,
        this + DaObjKameck::OFFSET_MODEL,
        index,
        3,
        (patched.as_ptr() as *const u32) as u32,
        0
    );
}

/// Advances the shared boss-effect intensity ramp and folds it into `+0xE8`.
///
/// The four-state machine lives in the REL's BSS word block based at
/// `0x8082F760`: mode `0x8082F76C`, intensity `0x8082F770`, phase
/// `0x8082F774` and counter `0x8082F778`. Mode `0` idles the intensity at
/// `0.0`, mode `1` ramps it from `0x80805DE8` up to `0x808063B8` (180) frames,
/// mode `2` holds it at `1.0` and any other mode ramps it back down from
/// `0x808063BC` (90) frames to `0x80805DEC`. All four arms use the exported
/// ratio helper `0x806601B0`, which returns `(counter - from) / (to - from)`
/// clamped to `0..1`.
///
/// While the class idle counter at `+0x694` (aged by [`update_tracked_object_slots_8070fab0`]) is zero
/// the phase at `0x8082F774` accumulates `intensity * 0x808063B0` and is then
/// re-snapped to the grid anchored at `0x80805DF0` with step
/// `16.0 * 0x808063A8` (`0x8070F9C0`). Finally the intensity is scaled by
/// `0x808063B0` into `+0xE8`, the same per-frame value the block/witchcraft
/// family publishes.
///
/// # Original
/// - Ghidra: `FUN_8070f7c0` at `0x8070F7C0` (500 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070f7c0_FUN_8070f7c0.c`
///
/// # Arguments
/// * `this` - owner of the shared class; idle counter `+0x694`, output `+0xE8`.
///
/// # Returns
/// `1` once `0x80095240` reports the scene ready, `0` otherwise.
///
/// # Side effects
/// Writes the four BSS words of the ramp, optionally writes `this + 0xE8`, and
/// calls `0x806601B0` (up to once) plus `0x8070F9C0` once.
///
/// # Safety
/// `this` must be live; the BSS ramp block and the `0x80805DE8`/`0x80805DEC`/
/// `0x80805DF0` scratch words must be mapped.
///
/// # Confidence
/// high - the gate, the four mode arms, both ramp tables and every store are
/// literal in the raw words. `0x8070F9C0` is called through the
/// `(f32, *f32, *f32)` shape read out of its own export: Ghidra dropped the
/// `f1` input, but the caller leaves the accumulated phase there and the callee
/// subtracts it (`fsubs f0,f0,f1`). `0x808063A8` is a signed-int `0x43300000`
/// conversion (48), so the snap step is `16.0 * 48.0`.
pub unsafe fn da_obj_kameck_pre_execute(this: usize) -> u32 {
    if platform::call1(0x8009_5240, this as u32) == 0 {
        return 0;
    }

    if DaObjKameck::at(this as usize).unk_694() == 0 {
        match platform::read_i32(crate::platform::rel(0x8082_F76C)) {
            0 => {
                platform::write_i32(crate::platform::rel(0x8082_F778), 0);
                platform::write_f32(crate::platform::rel(0x8082_F770), platform::read_f32(crate::platform::rel(0x807C_CA7C)));
            }
            1 => {
                let mut limit = crate::platform::GuestLocal::new( platform::read_i32(crate::platform::rel(0x8080_63B8)));
                // observed: the ratio helper takes (counter, from, to) as three
                // int pointers and only reads them.
                let ratio = call_u32x3_f32(
                    crate::platform::rel(0x8066_01B0),
                    crate::platform::rel(0x8082_F778),
                    crate::platform::rel(0x8080_5DE8),
                    ((limit.as_mut_ptr() as *mut i32)) as u32,
                );
                platform::write_f32(crate::platform::rel(0x8082_F770), ratio);
                let mut index = platform::read_i32(crate::platform::rel(0x8082_F778));
                if index >= *limit {
                    platform::write_i32(crate::platform::rel(0x8082_F76C), 2);
                    index = *limit;
                }
                platform::write_i32(crate::platform::rel(0x8082_F778), index + 1);
            }
            2 => {
                platform::write_i32(crate::platform::rel(0x8082_F778), 0);
                platform::write_f32(crate::platform::rel(0x8082_F770), platform::read_f32(crate::platform::rel(0x807C_CA78)));
            }
            _ => {
                let mut limit = crate::platform::GuestLocal::new( platform::read_i32(crate::platform::rel(0x8080_63BC)));
                if platform::read_i32(crate::platform::rel(0x8082_F778)) >= *limit {
                    platform::write_i32(crate::platform::rel(0x8082_F76C), 0);
                    platform::write_i32(crate::platform::rel(0x8082_F778), *limit);
                }
                // observed: the `to` term is the scratch word at `0x80805DEC`,
                // which is `0` in the shipped image, so this ramps downwards.
                let ratio = if *limit != 0 {
                    call_u32x3_f32(
                        crate::platform::rel(0x8066_01B0),
                        crate::platform::rel(0x8082_F778),
                        ((limit.as_mut_ptr() as *mut i32)) as u32,
                        crate::platform::rel(0x8080_5DEC),
                    )
                } else {
                    platform::read_f32(crate::platform::rel(0x807C_CA7C))
                };
                platform::write_f32(crate::platform::rel(0x8082_F770), ratio);
                let index = platform::read_i32(crate::platform::rel(0x8082_F778));
                platform::write_i32(crate::platform::rel(0x8082_F778), index + 1);
            }
        }
    }

    if DaObjKameck::at(this as usize).unk_694() == 0 {
        let mut step = crate::platform::GuestLocal::new(
            platform::read_f32(crate::platform::rel(0x807C_CA84)) * platform::read_i32(crate::platform::rel(0x8080_63A8)) as f32);
        let phase = platform::read_f32(crate::platform::rel(0x8082_F774))
            + platform::read_f32(crate::platform::rel(0x8082_F770)) * platform::read_f32(crate::platform::rel(0x8080_63B0));
        platform::write_f32(crate::platform::rel(0x8082_F774), phase);
        // observed: `0x8070F9C0` snaps the phase (its `f1` input) to the grid
        // anchored at `0x80805DF0` with the step computed above.
        let snapped = call_f32_u32x2_f32(
            crate::platform::rel(0x8070_F9C0),
            phase,
            crate::platform::rel(0x8080_5DF0),
            ((step.as_mut_ptr() as *mut f32)) as u32,
        );
        platform::write_f32(crate::platform::rel(0x8082_F774), snapped);
    }

    DBaseActor::at(this as usize).speed().set_x(platform::read_f32(crate::platform::rel(0x8082_F770)) * platform::read_f32(crate::platform::rel(0x8080_63B0)));
    1
}

/// Snaps a phase value onto a step grid anchored at a reference.
///
/// # Original
/// - Ghidra: `FUN_8070f9c0` at `0x8070_F9C0` (232 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070f9c0_FUN_8070f9c0.c`
///
/// # Arguments
/// * `f1` - the phase value carried in `f1` (Ghidra folds it into a `double`
///   first parameter; the raw `fsubs f0,f0,f1` proves it is the single-precision
///   input the C calls `param_1`).
/// * `anchor` - pointer to the grid anchor (`r3`, `*param_2`).
/// * `step` - pointer to the grid step (`r4`, `*param_3`).
///
/// # Returns
/// The snapped phase in `f1` (single precision).
///
/// # Side effects
/// None; all three inputs are read-only.
///
/// # Safety
/// `anchor` and `step` must point to readable `f32` values.
///
/// # Confidence
/// high - the exact prototype is `(f32, *f32, *f32) -> f32`; the zero-step
/// early return, the `fctiwz` truncation, the four `while` windows and the
/// `0x807C_CA7C` zero anchor are literal. The `bc 4,1` at `0x8070_FA24`
/// takes the non-positive-step arm when the `fcmpo` result is not `GT`, so the
/// positive-step fallthrough owns the first `while` pair.
pub unsafe fn snap_phase_to_grid_8070f9c0(f1: f32, anchor: usize, step: usize) -> f32 {
    let step_value = platform::read_f32(step);
    // 0x8070F9C8: the zero anchor is loaded once and also feeds the sign
    // test at 0x8070F9F8.
    let zero = platform::read_f32(crate::platform::rel(0x807C_CA7C));
    if step_value == zero {
        return platform::read_f32(anchor);
    }

    let reference = platform::read_f32(anchor);
    let quotient = (reference - f1) / step_value;
    // `fctiwz` gives the integer minimum for NaN, where `as i32` gives 0.
    // 0x8070FA0C..0x8070FA18: the integer goes back through the `0x4330`
    // double and the bias at 0x807C_CA90, rounded to single by `fsubs`.
    let biased = f64::from_bits(0x4330_0000_0000_0000 | u64::from(crate::rel_fill::fctiwz(quotient) ^ 0x8000_0000));
    let steps = (biased - crate::game::bases::read_f64(crate::platform::rel(0x807C_CA90))) as f32;
    let mut value = f1 + step_value * steps;

    if step_value > zero {
        while value < reference {
            value += step_value;
        }
        while value >= reference + step_value {
            value -= step_value;
        }
    } else {
        while value > reference {
            value += step_value;
        }
        while value <= reference + step_value {
            value -= step_value;
        }
    }
    value
}

/// Re-places the actor on the `0x8080_63A8`-wide launch grid while its `+0x694`
/// index is below `0x8080_5EA0`.
///
/// # Original
/// - Ghidra: `FUN_807103d0` at `0x8071_03D0` (296 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807103d0_FUN_807103d0.c`
///
/// # Arguments
/// * `this` - live actor; index `+0x694`, animation record `+0x7B0`, position
///   `+0xAC`/`+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x694 < *(i32)0x8080_5EA0` (29) it takes the three `u32` fields of
/// the `+0x7B0` record, scales them by `16.0`, snaps the phase through
/// [`snap_phase_to_grid_8070f9c0`] against `(0x8082_F760 - 16*record[2], 16*record[0] * 48)`
/// and writes the result to `+0xAC`; `+0xB0` becomes
/// `0x8082_F764 + 16*record[1]`.
///
/// # Safety
/// `this` must be live and `+0x7B0` must point to a readable three-word record;
/// the three `0x8082_F7xx` globals (main.dol) must be initialised.
///
/// # Confidence
/// medium - every instruction is accounted for (the `xoris` `0x8000`
/// conversions are plain unsigned→float, `0x807C_CA84 = 16.0` and
/// `0x8080_63A8 = 48`), but `0x8082_F760`/`0x8082_F764`/`0x8082_F774` live
/// outside `d_basesNP` (main.dol), so their values are read at run time rather
/// than folded.
pub unsafe fn wrap_position_on_grid_807103d0(this: usize) {
    let index = DaObjKameck::at(this as usize).unk_694();
    if index >= platform::read_i32(crate::platform::rel(0x8080_5EA0)) {
        return;
    }

    let record = DaObjKameck::at(this as usize).unk_7b0() as usize;
    let scale = 16.0f32;

    // Every word below is converted with `xoris 0x8000` against the
    // `0x43300000_80000000` bias (0x807CCA90), i.e. the **signed** int->float
    // idiom: a word of 0xFFFFFFFF is -1, not 4294967295.
    let step = scale * (platform::read_i32(crate::platform::rel(0x8080_63A8)) as f32);
    let anchor = platform::read_f32(crate::platform::rel(0x8082_F760)) - scale * (platform::read_i32(record + 8) as f32);
    let phase = platform::read_f32(crate::platform::rel(0x8082_F760))
        + platform::read_f32(crate::platform::rel(0x8082_F774))
        + scale * (platform::read_i32(record) as f32);

    let mut anchor_slot = crate::platform::GuestLocal::new( anchor);
    let mut step_slot = crate::platform::GuestLocal::new( step);
    let x = snap_phase_to_grid_8070f9c0(
        phase,
        (anchor_slot.as_mut_ptr() as *mut f32) as usize,
        (step_slot.as_mut_ptr() as *mut f32) as usize,
    );
    DBaseActor::at(this as usize).pos().set_x(x);
    DBaseActor::at(this as usize).pos().set_y(platform::read_f32(crate::platform::rel(0x8082_F764)) + scale * (platform::read_i32(record + 4) as f32));
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80711e30` at `0x80711E30` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80711e30_FUN_80711e30.c`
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
/// - Ghidra: `FUN_80711e30` at `0x80711E30` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80711e30_FUN_80711e30.c`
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
pub unsafe fn call_interface_slot_18_80711e30(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80711e60` at `0x80711E60` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80711e60_FUN_80711e60.c`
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
/// - Ghidra: `FUN_80711e60` at `0x80711E60` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80711e60_FUN_80711e60.c`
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
pub unsafe fn call_interface_slot_24_80711e60(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
