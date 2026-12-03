//! `daEnWaterPakkun_c`: 25 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// `Wm_en_pakkun` frame handler: wait for the target above the actor, then
/// time out into state `0x80B79678`.
///
/// The contact test runs once, while `+0x5EC` is clear and the target exists:
/// the target must be at or above `actor.y + 88.0` (`40.0 + 48.0`), and the
/// `0x801690E0` query on the animation holder must succeed. The common tail
/// then advances the animation, the sway and the effect, decrements `+0x5C4`
/// and switches state when it reaches zero.
///
/// # Original
/// - Ghidra: `FUN_80b23960` at `0x80B23960` (304 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23960_FUN_80b23960.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `Wm_en_pakkun` actor.
///
/// # Side effects
/// Writes `+0x5EC`, `+0x5C4`; invokes the `+0x544` and `+0x394` frame slots;
/// may call [`fn_80b23610`] and switch state.
///
/// # Safety
/// The actor, its target handle and both holders must be live.
///
/// # Confidence
/// medium - the guard, the height test and the countdown are literal; the
/// state record at `0x80B79678` and the two untranslated helpers are named by
/// address only.
pub unsafe fn fn_80b23960(actor: usize) {
    let target = call1(FN_80162D00, platform::read_u32(actor + 0x5F0)) as usize;

    if platform::read_u32(actor + 0x5EC) == 0 && target != 0 {
        if read_f32(crate::platform::rel(W110_NEAR_BAND)) + read_f32(crate::platform::rel(W110_HEIGHT_OFFSET)) + read_f32(actor + 0xB0)
            <= read_f32(target + 0xB0)
        {
            if call2_f64(FN_801690E0, 0.0, (actor + 0x584) as u32) != 0 {
                call3_f64(
                    crate::platform::rel(W110_FN_80B23890),
                    read_f32(crate::platform::rel(W110_STATE_HOLD)) as f64,
                    actor as u32,
                    1,
                );
                platform::write_u32(actor + 0x5EC, 1);
            }
        }
    }

    invoke_slot(actor + 0x544, 0x1C);
    call1(FN_8006CD90, actor as u32);
    call1(FN_800955F0, actor as u32);
    call1(crate::platform::rel(W110_FN_80B23480), actor as u32);
    platform::in_frame(crate::platform::rel(0x80B2_3650u32), || fn_80b23650(actor, target));

    let left = platform::read_i32(actor + 0x5C4) - 1;
    platform::write_i32(actor + 0x5C4, left);
    if left < 1 {
        platform::in_frame(crate::platform::rel(0x80B2_3610u32), || fn_80b23610(actor));
        w110_switch_state(actor, crate::platform::rel(W110_PAKKUN_STATE_B));
        invoke_slot(actor + 0x394, 0x1C);
    }
}

/// `Wm_en_pakkun` frame handler: hold for `+0x5E0` frames, then select state
/// `0x80B796B8`.
///
/// The tail is the same as [`fn_80b23960`]; the only extra test is the name of
/// the target, compared against `0x8082AA30`, which suppresses the state
/// switch.
///
/// # Original
/// - Ghidra: `FUN_80b23ab0` at `0x80B23AB0` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23ab0_FUN_80b23ab0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `Wm_en_pakkun` actor.
///
/// # Side effects
/// Decrements `+0x5E0`, advances the animation and may switch state.
///
/// # Safety
/// The actor, its target handle and both holders must be live.
///
/// # Confidence
/// medium - the guard and the name test are literal; the state record and the
/// two untranslated helpers are named by address only.
pub unsafe fn fn_80b23ab0(actor: usize) {
    let target = call1(FN_80162D00, platform::read_u32(actor + 0x5F0)) as usize;

    if platform::read_i32(actor + 0x5E0) > 0 {
        let left = platform::read_i32(actor + 0x5E0) - 1;
        platform::write_i32(actor + 0x5E0, left);
        if left == 0 {
            call3_f64(
                crate::platform::rel(W110_FN_80B23890),
                read_f32(crate::platform::rel(W110_STATE_HOLD)) as f64,
                actor as u32,
                2,
            );
        }
    }

    invoke_slot(actor + 0x544, 0x1C);
    call1(FN_8006CD90, actor as u32);
    call1(FN_800955F0, actor as u32);
    call1(crate::platform::rel(W110_FN_80B23480), actor as u32);
    platform::in_frame(crate::platform::rel(0x80B2_3650u32), || fn_80b23650(actor, target));

    if !w110_name_is(w110_name_object(target), crate::platform::rel(0x8082_AA30)) {
        w110_switch_state(actor, crate::platform::rel(W110_PAKKUN_STATE_C));
    }
}

/// `Wm_en_pakkun` frame handler: wait for a target descending into the actor,
/// then time out into state `0x80B796F8`.
///
/// Mirror of [`fn_80b23960`] with the comparison reversed (`target.y <=
/// actor.y + 88.0`) and a different countdown (`+0x5C8`).
///
/// # Original
/// - Ghidra: `FUN_80b23be0` at `0x80B23BE0` (304 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23be0_FUN_80b23be0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `Wm_en_pakkun` actor.
///
/// # Side effects
/// Writes `+0x5EC`, `+0x5C8`; may call [`fn_80b235d0`] and switch state.
///
/// # Safety
/// The actor, its target handle and both holders must be live.
///
/// # Confidence
/// medium - the guard and the reversed height test are literal; the state
/// record and the two untranslated helpers are named by address only.
pub unsafe fn fn_80b23be0(actor: usize) {
    let target = call1(FN_80162D00, platform::read_u32(actor + 0x5F0)) as usize;

    if platform::read_u32(actor + 0x5EC) == 0 && target != 0 {
        if read_f32(target + 0xB0)
            <= read_f32(crate::platform::rel(W110_NEAR_BAND)) + read_f32(crate::platform::rel(W110_HEIGHT_OFFSET)) + read_f32(actor + 0xB0)
        {
            if call2_f64(FN_801690E0, 0.0, (actor + 0x584) as u32) != 0 {
                call3_f64(
                    crate::platform::rel(W110_FN_80B23890),
                    read_f32(crate::platform::rel(W110_STATE_HOLD)) as f64,
                    actor as u32,
                    0,
                );
                platform::write_u32(actor + 0x5EC, 1);
            }
        }
    }

    invoke_slot(actor + 0x544, 0x1C);
    call1(FN_8006CD90, actor as u32);
    call1(FN_800955F0, actor as u32);
    call1(crate::platform::rel(W110_FN_80B23480), actor as u32);
    platform::in_frame(crate::platform::rel(0x80B2_3650u32), || fn_80b23650(actor, target));

    let left = platform::read_i32(actor + 0x5C8) - 1;
    platform::write_i32(actor + 0x5C8, left);
    if left < 1 {
        platform::in_frame(crate::platform::rel(0x80B2_35D0u32), || fn_80b235d0(actor));
        w110_switch_state(actor, crate::platform::rel(W110_PAKKUN_STATE_D));
        invoke_slot(actor + 0x394, 0x1C);
    }
}

/// `Wm_en_pakkun` frame handler: hold for `+0x5E0` frames, then select state
/// `0x80B79638` unless the target is `0x8082A9B0`.
///
/// # Original
/// - Ghidra: `FUN_80b23d30` at `0x80B23D30` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23d30_FUN_80b23d30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `Wm_en_pakkun` actor.
///
/// # Side effects
/// Decrements `+0x5E0`, advances the animation and may switch state.
///
/// # Safety
/// The actor, its target handle and both holders must be live.
///
/// # Confidence
/// medium - the guard and the name test are literal; the state record and the
/// two untranslated helpers are named by address only.
pub unsafe fn fn_80b23d30(actor: usize) {
    let target = call1(FN_80162D00, platform::read_u32(actor + 0x5F0)) as usize;

    if platform::read_i32(actor + 0x5E0) > 0 {
        let left = platform::read_i32(actor + 0x5E0) - 1;
        platform::write_i32(actor + 0x5E0, left);
        if left == 0 {
            call3_f64(
                crate::platform::rel(W110_FN_80B23890),
                read_f32(crate::platform::rel(W110_STATE_HOLD)) as f64,
                actor as u32,
                2,
            );
        }
    }

    invoke_slot(actor + 0x544, 0x1C);
    call1(FN_8006CD90, actor as u32);
    call1(FN_800955F0, actor as u32);
    call1(crate::platform::rel(W110_FN_80B23480), actor as u32);
    platform::in_frame(crate::platform::rel(0x80B2_3650u32), || fn_80b23650(actor, target));

    if !w110_name_is(w110_name_object(target), crate::platform::rel(0x8082_A9B0)) {
        w110_switch_state(actor, crate::platform::rel(W110_PAKKUN_STATE_A));
    }
}

/// `Wm_en_pakkun` entry initialiser: selects state `3` and clears `+0x5D8`.
///
/// # Original
/// - Ghidra: `FUN_80b23e30` at `0x80B23E30` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23e30_FUN_80b23e30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `Wm_en_pakkun` actor.
///
/// # Side effects
/// Calls the state selector with state `3` and writes `+0x5D8`.
///
/// # Safety
/// The actor and its animation holder must be live.
///
/// # Confidence
/// high - the two operations are literal; only the selector body is
/// untranslated.
pub unsafe fn fn_80b23e30(actor: usize) {
    call3_f64(
        crate::platform::rel(W110_FN_80B23890),
        read_f32(crate::platform::rel(W110_ZERO)) as f64,
        actor as u32,
        3,
    );
    platform::write_u32(actor + 0x5D8, 0);
}

/// `Wm_en_pakkun` frame handler that keeps the `Wm_en_pakkunsweat` effect on
/// the actor's `+0x5F4` slot.
///
/// The common animation/sway tail runs first, then the `+0xA0` virtual of the
/// `+0x728` sub-object re-arms the effect at the actor position.
///
/// # Original
/// - Ghidra: `FUN_80b23e80` at `0x80B23E80` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23e80_FUN_80b23e80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `Wm_en_pakkun` actor.
///
/// # Side effects
/// Advances the animation and re-arms one effect.
///
/// # Safety
/// The actor, both holders and the `+0x728` sub-object must be live.
///
/// # Confidence
/// medium - the call sequence and the effect name are literal; the sway helper
/// at `0x80B23480` is untranslated.
pub unsafe fn fn_80b23e80(actor: usize) {
    invoke_slot(actor + 0x544, 0x1C);
    call1(FN_8006CD90, actor as u32);
    call1(FN_800955F0, actor as u32);
    call1(crate::platform::rel(W110_FN_80B23480), actor as u32);

    let sub = actor + 0x728;
    let vtable = platform::read_u32(sub) as usize;
    let raise = platform::read_u32(vtable + 0xA0) as usize;
    call6(
        raise,
        sub as u32,
        crate::platform::rel(W110_PAKKUN_SWEAT) as u32,
        0,
        (actor + 0x5F4) as u32,
        0,
        0,
    );
}

/// `Wm_en_pakkun` state entry: ensures state `2`, resets the horizontal speed
/// pair and seeds the side-dependent motion values.
///
/// The `+0x430` byte selects one of the four `0x80B32930` words for `+0xE8`;
/// `+0x114` and `+0xF8` take the fixed `-0.075` and `-2.0` entries. When the
/// attack record at `+0x428` is owned and its `+0x431` flag is below 4, the
/// two-offset effect `0x800E20A0` is raised. The body finishes with the
/// `+0x1EC` physics setup, the `+0x500` timer and sound `0x1B1`.
///
/// # Original
/// - Ghidra: `FUN_80b23f00` at `0x80B23F00` (316 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23f00_FUN_80b23f00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `Wm_en_pakkun` actor.
///
/// # Side effects
/// Writes `+0x274`, `+0x348`, `+0x459`, `+0xE8..+0x11C`, `+0x500`, `+0x5E8`;
/// calls the `+0x98` class virtual, the physics setup and one effect.
///
/// # Safety
/// The actor, its class vtable and the effect/sound managers must be live.
///
/// # Confidence
/// medium - every store is literal; the two `0x8042CCxx` operands are `f32`
/// values promoted to `f64`, following the identical wave-15 call site of
/// `0x800E20A0`.
pub unsafe fn fn_80b23f00(actor: usize) {
    if platform::read_u32(actor + 0x5E4) != 2 {
        call3_f64(
            crate::platform::rel(W110_FN_80B23890),
            read_f32(crate::platform::rel(W110_ZERO)) as f64,
            actor as u32,
            2,
        );
    }

    let vtable = platform::read_u32(actor + 0x60) as usize;
    call1(platform::read_u32(vtable + 0x98) as usize, actor as u32);

    let side = platform::read_u8(actor + 0x430);
    platform::write_u32(actor + 0x274, 0);
    platform::write_u8(actor + 0x459, side);
    platform::write_u8(actor + 0x348, side);
    write_f32(actor + 0x11C, 0.0);
    platform::write_u32(actor + 0x114, platform::read_u32(crate::platform::rel(W110_SIDE_TABLE) + 8));
    platform::write_u32(
        actor + 0xE8,
        platform::read_u32(crate::platform::rel(W110_SIDE_TABLE) + side as usize * 4),
    );
    write_f32(actor + 0xEC, 0.0);
    write_f32(actor + 0xF0, 0.0);
    write_f32(actor + 0xF4, 0.0);
    platform::write_u32(actor + 0xF8, platform::read_u32(crate::platform::rel(W110_SIDE_TABLE) + 12));
    write_f32(actor + 0xFC, 0.0);

    if platform::read_u32(actor + 0x428) != 0xFFFF_FFFF
        && platform::read_u8(actor + 0x431) < 4
    {
        // observed: r5 (`+0x428`) and r6 (`+0x431`, `extsb`) are left set; the
        // callee reads both.
        call6_f64x2(
            FN_800E20A0,
            read_f32(DAT_8042CC88) as f64,
            read_f32(DAT_8042CC8C) as f64,
            platform::read_u32(DAT_8042A050),
            actor as u32,
            platform::read_u32(actor + 0x428),
            platform::read_u8(actor + 0x431) as i8 as i32 as u32,
        );
    }

    platform::write_u32(actor + 0x5E8, 1);
    call5(
        FN_8006D090,
        (actor + 0x1EC) as u32,
        actor as u32,
        0,
        0,
        crate::platform::rel(W110_PHYSICS_ARGS) as u32,
    );
    platform::write_u16(actor + 0x500, 0x2D0);

    // observed: `lwz r31,-0x62A4(r4)` (`0x80429D5C`, the effect manager) and
    // `bl 0x80197F00`, not the sound manager and 0x80198C30.
    let manager = platform::read_u32(DAT_80429D5C);
    let mut point = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(FN_8006A4B0, point.as_mut_ptr() as u32, (actor + 0xAC) as u32);
    call4(FN_80197F00, manager, 0x1B1, point.as_ptr() as u32, 0);
}


/// Deleting destructor of the `0x80B247B0` state skeleton.
///
/// The same three-line body as [`fn_80b20860`]; the export allocates 88 bytes
/// here and 92 for its copy at `0x80B24810`, the difference being padding.
///
/// # Original
/// - Ghidra: `FUN_80b247b0` at `0x80B247B0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b247b0_FUN_80b247b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: the descriptor object being destroyed; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `state`, unchanged.
///
/// # Safety
/// `state` must be null or a live object of this class.
///
/// # Confidence
/// high - the guard and both calls are literal.
pub unsafe fn fn_80b247b0(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Second deleting destructor of the `0x80B247B0` state skeleton.
///
/// Byte-identical to [`fn_80b247b0`]; only the recorded size (92 instead of 88
/// bytes) differs, so the two entries are the class's normal and adjusted
/// deletion thunks.
///
/// # Original
/// - Ghidra: `FUN_80b24810` at `0x80B24810` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b24810_FUN_80b24810.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: the descriptor object being destroyed; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `state`, unchanged.
///
/// # Safety
/// `state` must be null or a live object of this class.
///
/// # Confidence
/// high - the body is the same literal guard/call pair as [`fn_80b247b0`].
pub unsafe fn fn_80b24810(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Returns the fixed state descriptor `0x80357BF4`.
///
/// # Original
/// - Ghidra: `FUN_80b24870` at `0x80B24870` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b24870_FUN_80b24870.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80357BF4`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the return value is the whole body.
pub unsafe fn fn_80b24870() -> u32 {
    0x8035_7BF4
}

/// Walks the `+0x30` owner chain and returns the object that stops it.
///
/// Five unrolled steps, each invoking the `+0xC` slot of the owner found at
/// `object + 0x30`, then a recursive call on the sixth owner. Same algorithm
/// as [`fn_80a50580`].
///
/// # Original
/// - Ghidra: `FUN_80b24960` at `0x80B24960` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b24960_FUN_80b24960.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: first object of the chain.
///
/// # Returns
/// The last object whose owner still reported zero, or the result of the
/// recursive walk.
///
/// # Side effects
/// Invokes the `+0xC` predicate of every owner visited.
///
/// # Safety
/// Every owner and its vtable must stay valid until the walk leaves it.
///
/// # Confidence
/// medium - the five steps and the recursion are literal; the `+0xC` slot's
/// argument is `// inferred:` from the live `r3`.
pub unsafe fn fn_80b24960(object: usize) -> usize {
    let mut current = object;
    let mut step = 0;
    while step < 5 {
        let owner = platform::read_u32(current + 0x30) as usize;
        let vtable = platform::read_u32(owner) as usize;
        // inferred: the +0xC slot takes the owner in r3 with no printed
        // argument.
        if call1(platform::read_u32(vtable + 0xC) as usize, owner as u32) != 0 {
            return current;
        }
        current = owner;
        step += 1;
    }
    platform::in_frame(crate::platform::rel(0x80B2_4960u32), || fn_80b24960(platform::read_u32(current + 0x30) as usize))
}

/// Compares the object's `:`-suffixed name with a candidate name.
///
/// `0x802E1C40` searches for `0x3A` (`:`) in each string; when the candidate
/// contains one, only its suffix is used, and the object's own suffix is then
/// compared with `0x802E1AB4`. Same trim-then-compare shape as
/// [`fn_80a50660`].
///
/// # Original
/// - Ghidra: `FUN_80b24a40` at `0x80B24A40` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b24a40_FUN_80b24a40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: object whose `+0x20` vtable slot supplies its name.
/// - `name`: candidate `char*`.
///
/// # Returns
/// `true` when the two suffixes compare equal.
///
/// # Side effects
/// Two vtable/string calls; no writes.
///
/// # Safety
/// Both strings must be NUL-terminated and the object's vtable valid.
///
/// # Confidence
/// medium - the shape is literal; the two `main.dol` callees are named only by
/// their role.
pub unsafe fn fn_80b24a40(object: usize, name: usize) -> bool {
    let mut suffix = name;
    let colon = call2(FN_802E1C40, name as u32, 0x3A);
    if colon != 0 {
        suffix = colon as usize + 1;
    }

    let vtable = platform::read_u32(object) as usize;
    let own = call1(platform::read_u32(vtable + 0x20) as usize, object as u32) as usize;
    let colon = call2(FN_802E1C40, own as u32, 0x3A);

    call2(FN_802E1AB4, colon.wrapping_add(1), suffix as u32) == 0
}

/// First argument-swapping forwarder of the `0x80B247B0` skeleton.
///
/// # Original
/// - Ghidra: `FUN_80b24b00` at `0x80B24B00` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b24b00_FUN_80b24b00.c`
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
/// low - the reshuffle is literal; the target and the words' roles are not
/// established.
pub unsafe fn fn_80b24b00(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second argument-swapping forwarder, identical to [`fn_80b24b00`].
///
/// # Original
/// - Ghidra: `FUN_80b24b30` at `0x80B24B30` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b24b30_FUN_80b24b30.c`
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
/// low - same literal reshuffle as [`fn_80b24b00`]; only the address differs.
pub unsafe fn fn_80b24b30(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Copies the world point of the model's joint 2 into `+0x5F4`.
///
/// `0x80168180(actor + 0x544, 2, buffer)` writes the joint transform of joint
/// `2` into a `52`-byte stack buffer and `0x8016F130(buffer, actor + 0x5F4)`
/// turns it into the world point that the `Wm_en_pakkun_foo` effect spawner
/// reads.
///
/// # Original
/// - Ghidra: `FUN_80b23200` at `0x80B23200` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23200_FUN_80b23200.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `Wm_en_pakkun` actor.
///
/// # Side effects
/// Writes the three-float point at `actor + 0x5F4`.
///
/// # Safety
/// The `+0x544` holder must be constructed and the two callees callable.
///
/// # Confidence
/// medium - both calls, the joint index and the buffer size are literal; the
/// two callees' roles are `// inferred:` from the consumer of `+0x5F4`.
pub unsafe fn fn_80b23200(actor: usize) {
    let mut buffer = crate::platform::GuestLocal::new( [0u32; 13]);
    call3(
        W94_FN_80168180,
        (actor + 0x544) as u32,
        2,
        buffer.as_mut_ptr() as u32,
    );
    call2(
        W94_FN_8016F130,
        buffer.as_ptr() as u32,
        (actor + 0x5F4) as u32,
    );
}

/// Hands the record word at `+4` to the actor and its `+0x258` vtable slot.
///
/// # Original
/// - Ghidra: `FUN_80b232b0` at `0x80B232B0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b232b0_FUN_80b232b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `Wm_en_pakkun` actor.
/// - `_context`: unused by the body; present in the original signature.
/// - `record`: record whose second word is forwarded.
///
/// # Returns
/// The constant `1`.
///
/// # Side effects
/// One direct call and one virtual call with the same word.
///
/// # Safety
/// `actor`, `record + 4` and the class vtable must be valid.
///
/// # Confidence
/// high - both calls and the constant return are literal.
pub unsafe fn fn_80b232b0(actor: usize, _context: u32, record: usize) -> u32 {
    let value = platform::read_u32(record + 4);
    call2(W94_FN_80096CA0, actor as u32, value);
    let vtable = platform::read_u32(actor + 0x60) as usize;
    call2(platform::read_u32(vtable + 0x258) as usize, actor as u32, value);
    1
}

/// Sets the `+0x550` flag of the actor found through the `+0x5F0` handle.
///
/// # Original
/// - Ghidra: `FUN_80b235d0` at `0x80B235D0` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b235d0_FUN_80b235d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `Wm_en_pakkun` actor.
///
/// # Side effects
/// May write `1` at `+0x550` of the resolved object.
///
/// # Safety
/// The `+0x5F0` handle must be null or valid for `0x80162D00`.
///
/// # Confidence
/// high - the handle lookup, the guard and the store are literal.
pub unsafe fn fn_80b235d0(actor: usize) {
    let target = call1(W94_FN_80162D00, platform::read_u32(actor + 0x5F0)) as usize;
    if target != 0 {
        platform::write_u32(target + 0x550, 1);
    }
}

/// Sets the `+0x554` flag of the actor found through the `+0x5F0` handle.
///
/// Same body as [`fn_80b235d0`] with the `+0x554` field.
///
/// # Original
/// - Ghidra: `FUN_80b23610` at `0x80B23610` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23610_FUN_80b23610.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `Wm_en_pakkun` actor.
///
/// # Side effects
/// May write `1` at `+0x554` of the resolved object.
///
/// # Safety
/// The `+0x5F0` handle must be null or valid for `0x80162D00`.
///
/// # Confidence
/// high - the handle lookup, the guard and the store are literal.
pub unsafe fn fn_80b23610(actor: usize) {
    let target = call1(W94_FN_80162D00, platform::read_u32(actor + 0x5F0)) as usize;
    if target != 0 {
        platform::write_u32(target + 0x554, 1);
    }
}

/// Allocates and initialises a `Wm_en_pakkun` actor (`0x858` bytes).
///
/// The body is bracketed by the `0x802DCD74`/`0x802DCDC0` register-save pair in
/// the image; neither call passes a value in. It allocates `0x858` bytes,
/// installs the class vtable at `+0x060`, initialises the archive handle, the
/// two holders, both effect sub-objects and the two pairs of state/flag words.
///
/// # Original
/// - Ghidra: `FUN_80b22ba0` at `0x80B22BA0` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b22ba0_FUN_80b22ba0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the unused `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The image ends `mr r3,r29` /
///   `bl _restgpr_27`, so the allocation is the return value.
///
/// # Returns
/// The newly allocated actor, or `0` when `0x801628C0` failed.
///
/// # Side effects
/// Allocates `0x858` bytes and writes the whole actor header described in the
/// section comment.
///
/// # Safety
/// Must run in the world-map actor context; `0x801628C0` must be the live
/// allocator and every `0x8016xxxx`/`0x802D7AA0` helper must accept a fresh
/// zeroed block.
///
/// # Confidence
/// high - the allocation size, vtable stores and every field offset are
/// literal; the body ends with the `mr r3,r29` return of the allocation.
pub unsafe fn fn_80b22ba0() -> usize {
    let actor = call1(FN_801628C0, 0x858) as usize;

    if actor != 0 {
        call1(FN_80094E80, actor as u32);
        platform::write_u32(actor + 0x60, crate::platform::rel(W110_PAKKUN_VTABLE));
        call1(FN_80069020, (actor + 0x524) as u32);
        platform::write_u32(actor + 0x540, 0);
        call1(FN_80169CD0, (actor + 0x544) as u32);
        call1(FN_80168D10, (actor + 0x584) as u32);
        platform::write_u32(actor + 0x584, crate::platform::rel(W110_ANIM_VTABLE));
        platform::write_u16(actor + 0x5BC, 0);
        platform::write_u16(actor + 0x5BE, 0);
        platform::write_u32(actor + 0x5E8, 0);
        platform::write_u32(actor + 0x5F0, 0);
        call1(FN_802D7AA0, (actor + 0x600) as u32);
        platform::write_u32(actor + 0x714, 0);
        platform::write_u32(actor + 0x718, 0);
        platform::write_u8(actor + 0x71C, 0);
        platform::write_u8(actor + 0x71D, 0);
        platform::write_u32(actor + 0x720, 0);
        platform::write_u32(actor + 0x724, 0);
        platform::write_u32(actor + 0x600, W110_EFFECT_VTABLE);
        call1(FN_802D7AA0, (actor + 0x728) as u32);
        platform::write_u32(actor + 0x83C, 0);
        platform::write_u32(actor + 0x840, 0);
        platform::write_u8(actor + 0x844, 0);
        platform::write_u8(actor + 0x845, 0);
        platform::write_u32(actor + 0x848, 0);
        platform::write_u32(actor + 0x84C, 0);
        platform::write_u32(actor + 0x728, W110_EFFECT_VTABLE);
    }

    actor
}

/// Binds the `g3d/pakkun_water.brres` model and its `pakkun_water`/`foo`
/// animations to a `Wm_en_pakkun` actor.
///
/// The archive handle goes to `+0x524`, the model to `+0x540`, the model
/// record to `+0x544` (with the 32-byte node slot) and the animation holder to
/// `+0x584` (with the `+0x540` model and the `foo` clip).
///
/// # Original
/// - Ghidra: `FUN_80b22e00` at `0x80B22E00` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b22e00_FUN_80b22e00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `Wm_en_pakkun` actor.
///
/// # Side effects
/// Loads an archive and writes `+0x540`, `+0x544`, `+0x584` and the model
/// record's node slot.
///
/// # Safety
/// The actor must be live and the actor archive system initialised.
///
/// # Confidence
/// high - the archive, model, node list, clip binder and every field offset are
/// literal.
pub unsafe fn fn_80b22e00(actor: usize) {
    call5(
        FN_800690C0,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    let archive = call3(
        FN_800DF180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(W110_PAKKUN_MODEL) as u32,
        crate::platform::rel(W110_PAKKUN_BRRES) as u32,
    );
    platform::write_u32(actor + 0x540, archive);

    let mut node = crate::platform::GuestLocal::new( [0u32; 8]);
    node[0] = call2(FN_80239E30, (actor + 0x540) as u32, crate::platform::rel(W110_PAKKUN_MODEL) as u32);

    call6(
        FN_80169D90,
        (actor + 0x544) as u32,
        node.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0x20,
        1,
        0,
    );
    call1(FN_80064BD0, (actor + 0x544) as u32);

    let motion = crate::platform::GuestLocal::new( call2(FN_8023A0B0, (actor + 0x540) as u32, crate::platform::rel(W110_PAKKUN_CLIP) as u32));
    // observed: the export keeps the `0x80239E30` result in `local_24` and the
    // `0x8023A0B0` result in `local_28`, then passes the two addresses in that
    // order.
    let node_value = crate::platform::GuestLocal::new( node[0]);
    call5(
        FN_801650D0,
        (actor + 0x584) as u32,
        ((node_value.as_ptr() as *const u32)) as u32,
        ((motion.as_ptr() as *const u32)) as u32,
        (actor + 0x524) as u32,
        0,
    );
    call1(FN_800690E0, (actor + 0x524) as u32);
}

/// Spawns the `0x14D` effect above a `Wm_en_pakkun` actor and links it back.
///
/// The effect is created at the actor's x/z and `y + 48.0`, then the actor's
/// first word is stored into the effect at `+0x570`.
///
/// # Original
/// - Ghidra: `FUN_80b23540` at `0x80B23540` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23540_FUN_80b23540.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `Wm_en_pakkun` actor.
///
/// # Returns
/// The effect's first word (`*puVar1`), or 0 when creation failed.
///
/// # Side effects
/// Creates one effect actor and writes its `+0x570`.
///
/// # Safety
/// The actor must be live and the effect manager ready.
///
/// # Confidence
/// high - the position copy, `48.0` lift and the two stores are literal.
pub unsafe fn fn_80b23540(actor: usize) -> u32 {
    let mut position = crate::platform::GuestLocal::at_frame(8, [
        platform::read_u32(actor + 0xAC),
        platform::read_u32(actor + 0xB0),
        platform::read_u32(actor + 0xB4),
    ]);
    position[1] = (read_f32(crate::platform::rel(W110_HEIGHT_OFFSET)) + read_f32(actor + 0xB0)).to_bits();

    let effect = call6(0x8006_4680, 0x14D, actor as u32, 0, position.as_ptr() as u32, 0, 0);
    if effect == 0 {
        return 0;
    }

    let effect = effect as usize;
    platform::write_u32(effect + 0x570, platform::read_u32(actor));
    platform::read_u32(effect)
}

/// Places the `Wm_en_pakkun` `foo` effect at the actor's position.
///
/// The effect height is `1.0` unless a target is supplied, in which case it is
/// `0.2 + 0.8 * (target.y - (actor.y + 48.0)) / 96.0`. The effect sub-object at
/// `+0x600` is then given the name `Wm_en_pakkun_foo` and the `+0x5F4` target,
/// positioned with the three-float vector, and refreshed.
///
/// # Original
/// - Ghidra: `FUN_80b23650` at `0x80B23650` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23650_FUN_80b23650.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `Wm_en_pakkun` actor.
/// - `target` - the followed target, or 0 for the default height.
///
/// # Side effects
/// Calls the `+0xA0` and `+0x7C` virtuals of the effect sub-object and the
/// `0x8016CFD0` refresh.
///
/// # Safety
/// `actor` must be live; `target` must be null or a live actor.
///
/// # Confidence
/// high - the blend, the name argument and the three virtual slots are
/// literal.
pub unsafe fn fn_80b23650(actor: usize, target: usize) {
    let mut height = crate::platform::GuestLocal::new( [read_f32(crate::platform::rel(W110_ONE)); 3]);

    if target != 0 {
        height[1] = read_f32(crate::platform::rel(W110_HEIGHT_LOW))
            + (read_f32(crate::platform::rel(W110_HEIGHT_SCALE))
                * (read_f32(target + 0xB0)
                    - (read_f32(crate::platform::rel(W110_HEIGHT_OFFSET)) + read_f32(actor + 0xB0))))
                / read_f32(crate::platform::rel(W110_HEIGHT_SPAN));
    }

    let sub = actor + 0x600;
    let vtable = platform::read_u32(sub) as usize;
    let raise = platform::read_u32(vtable + 0xA0) as usize;
    call6(
        raise,
        sub as u32,
        crate::platform::rel(W110_PAKKUN_FOO) as u32,
        0,
        (actor + 0x5F4) as u32,
        0,
        0,
    );

    let vtable = platform::read_u32(sub) as usize;
    let place = platform::read_u32(vtable + 0x7C) as usize;
    call3(place, sub as u32, height.as_ptr() as u32, 0);

    call1(W110_FN_8016CFD0, sub as u32);
}

/// Tests whether the `Wm_en_pakkun` target is in a state that allows contact.
///
/// The four runtime name objects at `0x80357BF4`, `0x8082AAF0`, `0x8082AAB0`
/// and `0x80358004` form two nested tests; when the last one matches, the
/// function returns 0 (no contact), otherwise 1.
///
/// # Original
/// - Ghidra: `FUN_80b23720` at `0x80B23720` (364 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23720_FUN_80b23720.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `Wm_en_pakkun` actor; `+0x5F0` holds the target handle.
///
/// # Returns
/// 0 when the target matches the final name object, 1 otherwise (and 1 when
/// the handle does not resolve).
///
/// # Side effects
/// Resolves the handle through `0x80162D00` and calls the name virtuals of the
/// target's `+0x394` object.
///
/// # Safety
/// The handle must be resolvable and the target's `+0x394` object valid.
///
/// # Confidence
/// medium - the branch structure is literal, but the four compared objects are
/// unnamed `main.dol` BSS values, so their roles are unknown.
pub unsafe fn fn_80b23720(actor: usize) -> u32 {
    let target = call1(FN_80162D00, platform::read_u32(actor + 0x5F0)) as usize;
    if target == 0 {
        return 1;
    }

    // observed: the first call in the export loses its argument; the three
    // sibling calls pass the `+0x394` holder, so the same receiver is used.
    let mut first = true;
    let mut second = true;

    if w110_name_is(w110_name_object(target), 0x8035_7BF4) {
        if w110_name_is(w110_name_object(target), crate::platform::rel(0x8082_AAF0)) {
            first = false;
        }
    }
    if !first {
        if w110_name_is(w110_name_object(target), crate::platform::rel(0x8082_AAB0)) {
            second = false;
        }
    }
    if second {
        return 1;
    }

    if w110_name_is(w110_name_object(target), 0x8035_8004) {
        0
    } else {
        1
    }
}

// --- 126b.10 `0x80B23480` `daEnWaterPakkun_c` bob ----------------------------

/// Bobs the water pakkun's height and pitch from two independent phases.
///
/// `+0x5BC` advances `0x300` and its sine adds to `(rest height - 3.0)`; that
/// write happens between the two sine calls. `+0x5BE` then advances `0x200` and
/// its sine becomes `16384.0 + 4096.0 * sin`, truncated to the `s16` pitch
/// `+0x102`.
///
/// # Original
/// - Ghidra: `FUN_80b23480` at `0x80B23480` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23480_FUN_80b23480.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnWaterPakkun_c` actor; `+0x5BC`/`+0x5BE` the `s16`
///   phases, `+0x5C0` the rest height, `+0x102` the `s16` pitch.
///
/// # Side effects
/// Writes `+0x5BC`, `+0x0B0`, `+0x5BE` and `+0x102`; calls `0x80237BD0` twice.
///
/// # Safety
/// None beyond the `this` pointer.
///
/// # Confidence
/// high - the two steps, the `3.0` sink, the `16384.0`/`4096.0` pitch pair and
/// the `fctiwz` truncation are literal; both `qr3` loads are u16 widenings.
pub unsafe fn fn_80b23480(this: usize) {
    let height_phase = read_i16(this + 0x5BC).wrapping_add(0x300);
    platform::write_u16(this + 0x5BC, height_phase as u16);
    let height = w141_sin16((height_phase as u16) as f32 * read_f32(crate::platform::rel(W144_F32_80B3290C)));
    let base = read_f32(this + 0x5C0) - read_f32(crate::platform::rel(W144_F32_80B328F4));

    let pitch_phase = read_i16(this + 0x5BE).wrapping_add(0x200);
    platform::write_u16(this + 0x5BE, pitch_phase as u16);
    write_f32(this + 0xB0, base + height);

    let pitch = read_f32(crate::platform::rel(W144_F32_80B32910))
        + read_f32(crate::platform::rel(W144_F32_80B32914))
            * w141_sin16((pitch_phase as u16) as f32 * read_f32(crate::platform::rel(W144_F32_80B3290C)));
    platform::write_u16(this + 0x102, pitch as i32 as u16);
}

// --- 132b.15 `0x80B23890` per-index clip rebind -----------------------------

/// Rebinds one clip of the `+0x584` holder from an indexed name table.
///
/// `+0x5E4` latches the index. The name pointer comes from the
/// `pointer/extra` pair table at `0x80B328B0`, `0x8023A0B0` resolves a clip id
/// from the `+0x540` model, `0x801651F0` attaches `(clip, name, extra)` to the
/// `+0x584`/`+0x544` pair, `0x80169F80` applies the incoming blend, and the holder
/// rate is set to `1.0`.
///
/// # Original
/// - Ghidra: `FUN_80b23890` at `0x80B23890` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23890_FUN_80b23890.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x540` model, `+0x544` owner, `+0x584` holder,
///   `+0x5E4` the latched index.
/// - `index`: entry of the `0x80B328B0` pair table.
/// - `scale`: blend passed to `0x80169F80` (the export loses it as a register
///   pair because `fmr f31,f1` keeps it in single precision).
///
/// # Side effects
/// Writes `+0x5E4` and rebinds the holder's clip.
///
/// # Safety
/// All three holders must be live and the table entry must be a valid name.
///
/// # Confidence
/// medium - every call and the `1.0` rate are literal; the third record word is
/// read from `0x80B328B4 + index*8` as the export shows, while the raw
/// `lwz r0,4(r5)` reads entry 0's word. All four entries hold `0`, so the two
/// readings are behaviourally identical.
pub unsafe fn fn_80b23890(this: usize, index: i32, scale: f32) {
    platform::write_i32(this + 0x5E4, index);

    let name = platform::read_u32(crate::platform::rel(0x80B3_28B0usize).wrapping_add((index as isize * 8) as usize));
    let extra = platform::read_u32(crate::platform::rel(0x80B3_28B4usize).wrapping_add((index as isize * 8) as usize));
    let clip = call2(FN_8023A0B0, (this + 0x540) as u32, name);

    let mut record = crate::platform::GuestLocal::new( [clip, name, extra]);
    call4(
        FN_801651F0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        record.as_mut_ptr() as u32,
        extra,
    );
    call3_f64(
        FN_80169F80,
        scale as f64,
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
    call2_f64(FN_801680E0, read_f32(crate::platform::rel(0x80B3_28EC)) as f64, (this + 0x584) as u32);
}
