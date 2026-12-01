//! `daEnIcicle_c`: 8 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// `daEnIcicle_c` `ParentChild` frame helper.
///
/// When the effect handle at `+0x5EC` is clear, the body respawns it through
/// [`fn_80a7e720`] with the cursor at `+0x618`. Otherwise, if the timer at
/// `+0x500` has elapsed and the contact test succeeds, it switches to
/// `0x80B731F8` (`ParentChild`).
///
/// # Original
/// - Ghidra: `FUN_80a7e8e0` at `0x80A7E8E0` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7e8e0_FUN_80a7e8e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - Icicle actor with the effect slot at `+0x5EC`.
///
/// # Side effects
/// May spawn an effect or switch state.
///
/// # Safety
/// The effect slot and vtable must be valid.
///
/// # Confidence
/// high - the two branches, the timer and the named descriptor are explicit.
pub unsafe fn fn_80a7e8e0(actor: usize) {
    if platform::read_u32(actor + 0x5EC) == 0 {
        fn_80a7e720(actor, platform::read_u32(actor + 0x618) as i32);
    } else if platform::read_u16(actor + 0x500) == 0
        && call1(crate::platform::rel(FN_80A7E640), actor as u32) != 0
    {
        let vtable = platform::read_u32(actor + 0x60) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(DESC_80B731F8) as u32,
        );
    }
}

/// Marks the spawned effect object as finished (`daEnIcicle_c` `DownMove`).
///
/// The handle at `+0x5EC` is resolved through `0x80162D00`; when found, the
/// word at `+0x61C` is set to 1.
///
/// # Original
/// - Ghidra: `FUN_80a7e960` at `0x80A7E960` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7e960_FUN_80a7e960.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - Icicle actor with the effect handle at `+0x5EC`.
///
/// # Side effects
/// Writes one word in the resolved effect object.
///
/// # Safety
/// The effect handle must be live when non-zero.
///
/// # Confidence
/// high - the lookup guard and store are explicit.
pub unsafe fn fn_80a7e960(actor: usize) {
    let effect = call1(FN_80162D00, platform::read_u32(actor + 0x5EC)) as usize;
    if effect != 0 {
        platform::write_u32(effect + 0x61C, 1);
    }
}

/// Releases the `Up` effect and enters `ParentCrea` (`daEnIcicle_c` `Vibration`).
///
/// When the handle at `+0x5EC` exists but no longer resolves, the body clears
/// the slot and switches to `0x80B73238` (`ParentCrea`).
///
/// # Original
/// - Ghidra: `FUN_80a7e9b0` at `0x80A7E9B0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7e9b0_FUN_80a7e9b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - Icicle actor with the effect handle at `+0x5EC`.
///
/// # Side effects
/// May clear `+0x5EC` and switch state.
///
/// # Safety
/// The effect handle and vtable must be valid.
///
/// # Confidence
/// high - the guard, slot clear and named descriptor are explicit.
pub unsafe fn fn_80a7e9b0(actor: usize) {
    let effect = platform::read_u32(actor + 0x5EC);
    if effect != 0 && call1(FN_80162D00, effect) == 0 {
        platform::write_u32(actor + 0x5EC, 0);
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(DESC_80B73238) as u32,
        );
    }
}

/// Arms the 240-frame wait and enters `ParentWait` (`daEnIcicle_c` `DownWait`).
///
/// When the timer at `+0x500` is clear, the body sets `+0x618` to 1, spawns
/// effect mode 1, writes `0xF0` frames, and switches to `0x80B731B8`
/// (`ParentWait`).
///
/// # Original
/// - Ghidra: `FUN_80a7ea40` at `0x80A7EA40` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7ea40_FUN_80a7ea40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - Icicle actor with timer `+0x500`.
///
/// # Side effects
/// Writes the timer and cursor, spawns an effect and switches state.
///
/// # Safety
/// The actor and vtable must be valid.
///
/// # Confidence
/// high - the guard and every store are explicit.
pub unsafe fn fn_80a7ea40(actor: usize) {
    if platform::read_u16(actor + 0x500) == 0 {
        platform::write_u32(actor + 0x618, 1);
        fn_80a7e720(actor, 1);
        platform::write_u16(actor + 0x500, 0xF0);
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(DESC_80B731B8) as u32,
        );
    }
}

/// Drives the `0..1` scale ramp and rewrites the two extent tables.
///
/// # Original
/// - Ghidra: `FUN_80a7eb60` at `0x80A7EB60` (280 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7eb60_FUN_80a7eb60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the scaled actor; `+0xDC` is the ramp, `+0x610` selects the large
///   or small extent table, `+0x148` the collision area.
///
/// # Side effects
/// Advances the ramp by `1/240` (clamping at `1.0` and dispatching the `+0xD4`
/// class slot with `0x80B732F8`), writes it to `+0xDC/+0xE0/+0xE4`, calls the
/// contact test, writes the three table-scaled extents plus `+0x188/+0x18C`,
/// the literal `-1.0`/`1.0` pair and then registers the collision area.
///
/// # Safety
/// The actor's class vtable and collision area must be live.
///
/// # Confidence
/// high - the ramp arithmetic, the clamp idiom, the two tables, the store order
/// and all three calls are literal; only the meaning of the extent quad is
/// inferred.
pub unsafe fn fn_80a7eb60(this: usize) {
    let ceiling = read_f32(crate::platform::rel(W133_DAT_80B2E248));
    let mut ramp = crate::game::layouts::DBaseActor::at(this as usize).scale().x() + read_f32(crate::platform::rel(W133_DAT_80B2E284));

    // observed: `fcmpo` + `cror 2,1,2` + `bne` is the NaN-safe `>= 1.0` test.
    if ramp >= ceiling {
        w130_state_call(this, crate::platform::rel(W133_TOKEN_80B732F8));
        ramp = ceiling;
    }
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(ramp);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(ramp);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(ramp);

    call1(crate::platform::rel(W133_FN_80A7E630), this as u32);

    let table = if crate::game::layouts::DaEnIcicle::at(this as usize).unk_610() == 0 {
        crate::platform::rel(W133_TABLE_80B2E200)
    } else {
        crate::platform::rel(W133_TABLE_80B2E224)
    };
    let low = read_f32(table + 4);
    let mid = read_f32(table + 8);
    let high = read_f32(table + 12);

    // observed: the three extents are stored out of the order they are read.
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_24(mid * ramp);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_28(high * ramp);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_20(low * ramp);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_40(read_f32(crate::platform::rel(W133_DAT_80B2E254)) * ramp);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_44(read_f32(crate::platform::rel(W133_DAT_80B2E258)) * ramp);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_48(read_f32(crate::platform::rel(W133_DAT_80B2E25C)));
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_4c(ceiling);

    call1(W133_FN_8008C330, (this + 0x148) as u32);
}

/// Resets the `+0x548` sub-object and raises effect `0x2D9` at the actor.
///
/// # Original
/// - Ghidra: `FUN_80a7ed20` at `0x80A7ED20` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7ed20_FUN_80a7ed20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x548` is a sub-object holding its vtable at offset 0,
///   `+0x588` the animation state and `+0x60` the class vtable.
///
/// # Side effects
/// Calls sub-object slot `+0x1C`, may dispatch class slot `+0xD4`, spawns effect
/// `0x2D9` with the actor's own `+0` word as owner and calls the
/// `0x80A7E630` thunk.
///
/// # Safety
/// The sub-object, the class vtable and the effect system must be live.
///
/// # Confidence
/// high - the two dispatches, the `0x2D9` id, the owner word and the `+0xAC`
/// position copy are literal.
pub unsafe fn fn_80a7ed20(this: usize) {
    let sub_object = crate::game::layouts::DaEnIcicle::at(this as usize).unk_548() as usize;
    let _ = call1(
        platform::read_u32(sub_object + 0x1C) as usize,
        (this + 0x548) as u32,
    );

    if call1(W135_FN_80169020, (this + 0x588) as u32) != 0 {
        let _ = w134_class_slot2(this, 0xD4, crate::platform::rel(W135_TOKEN_80B73378));
    }

    // observed: `+0` is the actor's own id/handle, not an address of `this`.
    let owner = platform::read_u32(this);
    let mut pos = crate::platform::GuestLocal::new( [0u32; 3]);
    let _ = call2(
        W135_FN_8006A4B0,
        pos.as_mut_ptr() as u32,
        (this + 0xAC) as u32,
    );
    let _ = call5(
        W135_FN_80199390,
        platform::read_u32(W135_PTR_80429D60),
        0x2D9,
        owner,
        pos.as_ptr() as u32,
        0,
    );
    // observed: 0x80A7E630 is an 8-byte thunk, `addi r3,r3,0x5FC` plus a tail
    // branch to 0x800944C0.
    let _ = call1(crate::platform::rel(W135_FN_80A7E630), this as u32);
}

/// Resets the `+0x548` sub-object and runs the per-frame chain.
///
/// # Original
/// - Ghidra: `FUN_80a7ee20` at `0x80A7EE20` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7ee20_FUN_80a7ee20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x548` is a sub-object holding its vtable at offset 0,
///   `+0x1EC` the shared body object, `+0xAC` the position latch.
///
/// # Side effects
/// Calls sub-object slot `+0x1C`, then `0x8006CDE0`, `0x800955F0`, the
/// conditional `fn_80a7e780`, `0x80097170(1.0, this, this+0xAC)` and the
/// `0x80A7E630` thunk, in that order.
///
/// # Safety
/// The sub-object and the class vtable must be live.
///
/// # Confidence
/// high - the dispatch loads the sub-object vtable before computing the
/// receiver, and the six-call order is straight-line.
pub unsafe fn fn_80a7ee20(this: usize) {
    let sub_object = crate::game::layouts::DaEnIcicle::at(this as usize).unk_548() as usize;
    let _ = call1(
        platform::read_u32(sub_object + 0x1C) as usize,
        (this + 0x548) as u32,
    );

    let _ = call1(W136_FN_8006CDE0, this as u32);
    let _ = call1(W136_FN_800955F0, this as u32);
    if call1(W136_FN_80072BC0, (this + 0x1EC) as u32) != 0 {
        fn_80a7e780(this);
    }
    let _ = call3_f64(
        W136_FN_80097170,
        read_f32(crate::platform::rel(W136_DAT_80B2E248)) as f64,
        this as u32,
        (this + 0xAC) as u32,
    );
    let _ = call1(crate::platform::rel(W136_FN_80A7E630), this as u32);
}

/// Icicle state step: the `+0x61C` guard, the `Vibration` dispatch, then the
/// `+0x5FC` tail thunk.
///
/// # Original
/// - Ghidra: `FUN_80a7eca0` at `0x80A7ECA0` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7eca0_FUN_80a7eca0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the Icicle actor; `+0x61C` is the guard word and `+0x60` the
///   class vtable.
///
/// # Side effects
/// When `+0x61C != 0` the class slot `+0xD4` is called with `r4 = 0x80B73338`
/// (the `Vibration` descriptor). Then the 8-byte thunk `0x80A7E630`
/// (`addi r3,r3,0x5FC`, tail branch to `0x800944C0`) runs with `r3 = this`.
///
/// # Safety
/// The actor and its `+0x60` vtable must be live.
///
/// # Confidence
/// high - the `lwz`/`cmpwi`/`beq`, the `+0xD4` slot load, the `mtctr`/`bctrl`
/// and the `mr r3,r31` + `bl` are literal; the `+0xD4` shape is exactly
/// [`w134_class_slot2`].
pub unsafe fn fn_80a7eca0(this: usize) {
    if crate::game::layouts::DaEnIcicle::at(this as usize).unk_61c() != 0 {
        w134_class_slot2(this, 0xD4, crate::platform::rel(W138_TOKEN_80B73338));
    }
    // observed: the thunk at 0x80A7E630 is `addi r3,r3,0x5FC` + `b 0x800944C0`;
    // r3 is r31 (the incoming `this`), not the virtual call's result.
    call1(crate::platform::rel(W135_FN_80A7E630), this as u32);
}
