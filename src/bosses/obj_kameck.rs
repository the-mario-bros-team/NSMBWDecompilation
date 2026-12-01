//! `daObjKameck_c`: 8 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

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
pub unsafe fn fn_80710520(actor: usize) {
    let mut pane = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A270, actor + 0x540, crate::platform::rel(0x8080_5DB8u32))]);
    abi_call5!(
        0x8016_7800,
        actor + 0x584,
        actor + 0x544,
        pane.as_mut_ptr() as u32,
        0,
        0
    );
    vmethod1(actor + 0x544, 0x18, (actor + 0x584) as u32);
    call_f32_u32x2(
        0x8016_7B40,
        platform::read_f32(crate::platform::rel(0x807C_CA78)),
        (actor + 0x584) as u32,
        0,
    );
    platform::write_f32(actor + 0x1610, platform::read_f32(crate::platform::rel(0x807C_CA7C)));
    abi_call1!(0x8007_F900, actor + 0x5B0);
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
pub unsafe fn fn_807105c0(actor: usize) {
    vmethod0(actor + 0x584, 0x14);
    // unknown: 0x807103D0 rebuilds the +0x7C transform from the record table; it
    // is called with the actor in r3 and is not reconstructed in this pass.
    abi_call1!(crate::platform::rel(0x8071_03D0), actor);

    if (platform::read_u32(actor + 0x688) & 4) == 0 {
        let mode = platform::read_i32(crate::platform::rel(0x8082_F76C));
        if mode == 1 {
            platform::write_f32(
                actor + 0x1610,
                platform::read_f32(crate::platform::rel(0x807C_CA78)) - platform::read_f32(crate::platform::rel(0x8082_F770)),
            );
        } else if mode == 2 {
            platform::write_u32(actor + 0x1610, platform::read_u32(crate::platform::rel(0x807C_CA7C)));
        }
    } else {
        abi_call1!(0x8007_F950, actor + 0x5B0);
        let dispatch = ptr_at(ptr_at(actor + 0x60) + 0xD4);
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
pub unsafe fn fn_80710690(actor: usize) {
    let mut pane = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A270, actor + 0x540, crate::platform::rel(0x8080_5DB8u32))]);
    abi_call5!(
        0x8016_7800,
        actor + 0x584,
        actor + 0x544,
        pane.as_mut_ptr() as u32,
        0,
        0
    );
    vmethod1(actor + 0x544, 0x18, (actor + 0x584) as u32);
    call_f32_u32x2(
        0x8016_7B40,
        platform::read_f32(crate::platform::rel(0x807C_CA78)),
        (actor + 0x584) as u32,
        0,
    );

    let record = platform::read_u32(actor + 0x7B0) as usize;
    let column = platform::read_u32(record + 0xC) as i32;
    let row = platform::read_u32(record + 8) as i32;
    // observed: `16.0 * 0.5` is the literal `0x807CCA84 * 0x807CCA88` product and
    // the `^0x80000000` construction is a signed int-to-double conversion.
    let scale = platform::read_f32(crate::platform::rel(0x807C_CA84)) * platform::read_f32(crate::platform::rel(0x807C_CA88));
    let offset_x = scale * row as f32;
    let offset_y = -(scale * column as f32);

    let spawn = crate::platform::GuestLocal::new( [
        platform::read_f32(actor + 0xAC) + offset_x,
        platform::read_f32(actor + 0xB0) + offset_y,
        platform::read_f32(actor + 0xB4) + platform::read_f32(crate::platform::rel(0x807C_CAA0)),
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

    let dispatch = ptr_at(ptr_at(actor + 0x7C0) + 0xA0);
    abi_call6!(
        dispatch,
        (actor + 0x7C0) as u32,
        name,
        0,
        spawn.as_ptr() as u32,
        0,
        0
    );

    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x590,
        sample.as_ptr() as u32,
        0
    );
    platform::write_u32(actor + 0x1614, 0);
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
pub unsafe fn fn_80711270(actor: usize) {
    let record = platform::read_u32(actor + 0x7B0) as usize;
    let row = platform::read_i32(record + 8);
    let column = platform::read_i32(record + 0xC);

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
        actor + 0x544,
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

    abi_call1!(0x8007_F950, actor + 0x5B0);
    platform::write_u32(actor + 0x1610, platform::read_u32(crate::platform::rel(0x807C_CA7C)));

    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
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
pub unsafe fn fn_80711550(actor: usize) {
    abi_call1!(0x8007_F950, actor + 0x5B0);
    platform::write_u32(actor + 0x1610, platform::read_u32(crate::platform::rel(0x807C_CA7C)));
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
pub unsafe fn fn_807116c0(actor: usize) {
    vmethod0(actor + 0x584, 0x14);
    abi_call1!(crate::platform::rel(0x8071_03D0), actor);

    let zero = platform::read_f32(crate::platform::rel(0x807C_CA7C));
    let step = platform::read_f32(crate::platform::rel(0x807C_CA78)) / platform::read_i32(crate::platform::rel(0x8080_63BC)) as f32;
    let mut timer = platform::read_f32(actor + 0x1610) - step;
    // observed: `fVar2 = 0.0; if (0.0 < fVar1) fVar2 = fVar1;` clamps at zero.
    if timer < zero {
        timer = zero;
    }
    platform::write_f32(actor + 0x1610, timer);

    if timer <= zero {
        let dispatch = ptr_at(ptr_at(actor + 0x60) + 0xD4);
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
pub unsafe fn fn_80711590(this: usize) {
    let snapshot = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let gate = platform::read_i32(crate::platform::rel(0x8080_5EA0));
    if crate::game::layouts::DaObjKameck::at(this as usize).unk_694() < gate {
        // observed: r3 still holds `this`; Ghidra prints no argument.
        abi_call1!(crate::platform::rel(0x8071_03D0), this);
    }

    let reference = platform::read_f32(crate::platform::rel(0x8080_63B0));
    let zero = platform::read_f32(crate::platform::rel(0x807C_CA7C));
    let current = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let crossed =
        (zero < reference && snapshot < current) || (reference < zero && current < snapshot);
    if crossed
        && call_f32_1(0x800B_2EF0, crate::platform::rel(0x8080_5EA0)) < platform::read_f32(crate::platform::rel(0x8080_63DC))
        && crate::game::layouts::DaObjKameck::at(this as usize).unk_694() < platform::read_i32(crate::platform::rel(0x8080_5EA0))
    {
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        let method = platform::read_u32(vtable + 0xD4) as usize;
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
pub unsafe fn fn_807108b0(this: usize) {
    let model = crate::game::layouts::DaObjKameck::at(this as usize).unk_7b0() as usize;
    let sound = platform::read_u32(0x8042_9D60) as usize;
    let mode = platform::read_i32(model + 0x10);

    let step = ptr_at(ptr_at(this + 0x584) + 0x14);
    abi_call1!(step, this + 0x584);
    abi_call1!(crate::platform::rel(0x8071_03D0), this);

    if crate::game::layouts::DaObjKameck::at(this as usize).unk_688() & 4 != 0 {
        abi_call1!(0x8007_F950, this + 0x5B0);
        let anim = ptr_at(ptr_at(this + 0x60) + 0xD4);
        abi_call2!(anim, this, crate::platform::rel(0x8082_F808u32));
        return;
    }

    let mut cap = crate::platform::GuestLocal::new( platform::read_i32(crate::platform::rel(0x8080_63C0)));
    let ratio = call_u32x3_f32(
        crate::platform::rel(0x8066_01B0),
        (this + 0x1614) as u32,
        crate::platform::rel(0x8080_5E38),
        ((cap.as_mut_ptr() as *mut i32)) as u32,
    );
    crate::game::layouts::DaObjKameck::at(this as usize).set_unk_1610(ratio);

    let mut matrix = crate::platform::GuestLocal::new( [0u32; 32]);
    abi_call2!(0x8006_CED0, matrix.as_mut_ptr() as u32, this);
    let update = ptr_at(ptr_at(this + 0x7C0) + 0xB0);
    abi_call4!(update, this + 0x7C0, matrix.as_ptr() as u32, 0, 0);

    let timer = crate::game::layouts::DaObjKameck::at(this as usize).unk_1614();
    if timer < *cap {
        if timer % 3 == 0 {
            // observed: two independent random draws scaled by 4.0.
            let first = call_f32_0(0x800B_2F50) * platform::read_f32(crate::platform::rel(0x8080_63C4));
            crate::game::layouts::DaObjKameck::at(this as usize).set_unk_6a4(first);
            crate::game::layouts::DaObjKameck::at(this as usize).set_unk_6a8(call_f32_0(0x800B_2F50) * platform::read_f32(crate::platform::rel(0x8080_63C4)));
            crate::game::layouts::DaObjKameck::at(this as usize).set_unk_6ac(platform::read_f32(crate::platform::rel(0x807C_CA7C)));
        }
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::DaObjKameck::at(this as usize).unk_6a4());
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(crate::game::layouts::DBaseActor::at(this as usize).pos().y() + crate::game::layouts::DaObjKameck::at(this as usize).unk_6a8());
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(crate::game::layouts::DBaseActor::at(this as usize).pos().z() + crate::game::layouts::DaObjKameck::at(this as usize).unk_6ac());
    }

    if platform::read_u32(crate::platform::rel(0x8082_F76C)) == 3 || platform::read_u32(crate::platform::rel(0x8082_F76C)) == 0 {
        let reset = ptr_at(ptr_at(this + 0x7C0) + 0x10);
        abi_call1!(reset, this + 0x7C0);
        let anim = ptr_at(ptr_at(this + 0x60) + 0xD4);
        abi_call2!(anim, this, crate::platform::rel(0x8082_F888u32));
        return;
    }
    if timer < *cap {
        return;
    }

    // Retire every live slot: the handle array is word-strided, the emitter
    // objects are `0x114`-byte records starting at `+0xA00`.
    let slots = crate::game::layouts::DaObjKameck::at(this as usize).unk_9fc();
    for index in 0..slots as usize {
        platform::write_u32(this + 0x15DC + index * 4, 0);
        let reset = ptr_at(ptr_at(this + 0xA00 + index * 0x114) + 0x10);
        abi_call1!(reset, this + 0xA00 + index * 0x114);
    }
    crate::game::layouts::DaObjKameck::at(this as usize).set_unk_9fc(0);

    // Pick the mode's enemy row by the weighted table at `0x808063F0`.
    let mut row = 0usize;
    if mode < 3 && mode >= 0 {
        let row_count = platform::read_i32(crate::platform::rel(0x8080_63EC) + mode as usize * 0x90);
        let draw = call_f32_0(0x800B_2EF0);
        let mut accumulated = 0.0f32;
        let mut offset = 0usize;
        let limit = if row_count < 7 { row_count } else { 7 };
        for _ in 0..limit.max(0) {
            let base = crate::platform::rel(0x8080_63F0) + mode as usize * 0x90 + offset;
            accumulated += platform::read_f32(base + 0x10);
            if draw < accumulated {
                row = base;
                break;
            }
            offset += 0x14;
        }
    }

    if row != 0 {
        let count = platform::read_i32(row);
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
            let base_x = platform::read_u32(model + 8);
            let base_y = platform::read_u32(model + 0xC);

            for index in 0..count as usize {
                let id = platform::read_u16(row + 4 + index * 2) as i16;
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
                let pos = crate::platform::GuestLocal::new( [
                    crate::game::layouts::DBaseActor::at(this as usize).pos().x() + offset_x,
                    crate::game::layouts::DBaseActor::at(this as usize).pos().y() + offset_y,
                    crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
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
                    let slot = crate::game::layouts::DaObjKameck::at(this as usize).unk_9fc() as usize;
                    platform::write_u32(
                        this + slot * 4 + 0x15DC,
                        platform::read_u32(object),
                    );
                    let emitter = this + slot * 0x114 + 0xA00;
                    let name: u32 = if id == 0x51 {
                        crate::platform::rel(0x8080_5E3C)
                    } else {
                        crate::platform::rel(0x8080_5E50)
                    };
                    let mut point = crate::platform::GuestLocal::new( [
                        platform::read_f32(object + 0xAC),
                        platform::read_f32(object + 0xB0),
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
                    crate::game::layouts::DaObjKameck::at(this as usize).set_unk_1608(-1);
                    crate::game::layouts::DaObjKameck::at(this as usize).set_unk_9fc(slot as i32 + 1);

                    if id == 0x85 && platform::read_i32(object + 0x5EC) < 0 {
                        platform::write_u32(
                            object + 0x5EC,
                            platform::read_u32(crate::platform::rel(0x80B2_B878)),
                        );
                        call_f32_u32x2(
                            0x8016_62F0,
                            platform::read_f32(crate::platform::rel(0x807C_CA7C)),
                            (object + 0x5C0) as u32,
                            0,
                        );
                        let switch = ptr_at(ptr_at(object + 0x60) + 0xD4);
                        abi_call2!(switch, object, crate::platform::rel(0x80B6_FB68u32));
                    }
                }
            }

            let coins = platform::read_i32(row + 0xC);
            if coins > 0 {
                let coin_pos = crate::platform::GuestLocal::new( [
                    crate::game::layouts::DBaseActor::at(this as usize).pos().x() + 8.0 * base_x as f32,
                    crate::game::layouts::DBaseActor::at(this as usize).pos().y()
                        + 8.0 * -(base_y.wrapping_add(1) as f32),
                    crate::game::layouts::DBaseActor::at(this as usize).pos().z() + platform::read_f32(crate::platform::rel(0x807C_CAB0)),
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
                            crate::game::layouts::DActor::at(this as usize).layer() as u32
                        ) as usize;
                        let slot = crate::game::layouts::DaObjKameck::at(this as usize).unk_9fc() as usize;
                        platform::write_u32(
                            this + slot * 4 + 0x15DC,
                            platform::read_u32(object),
                        );
                        let emitter = this + slot * 0x114 + 0xA00;
                        let mut point = crate::platform::GuestLocal::new( [
                            platform::read_f32(object + 0xAC),
                            platform::read_f32(object + 0xB0),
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
                        crate::game::layouts::DaObjKameck::at(this as usize).set_unk_9fc(slot as i32 + 1);
                    }
                }
            }
        }
    }

    abi_call1!(0x8007_F950, this + 0x5B0);
    let mut world_matrix = crate::platform::GuestLocal::new( [0u32; 32]);
    abi_call2!(0x8006_CED0, world_matrix.as_mut_ptr() as u32, this);
    let mut copy = crate::platform::GuestLocal::new( [0u32; 32]);
    abi_call2!(
        0x8006_A4B0,
        copy.as_mut_ptr() as u32,
        world_matrix.as_ptr() as u32
    );
    abi_call4!(0x8019_8C30, sound, 0x591, copy.as_ptr() as u32, 0);
    let anim = ptr_at(ptr_at(this + 0x60) + 0xD4);
    abi_call2!(anim, this, crate::platform::rel(0x8082_F848u32));
}
