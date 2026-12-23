//! `daEnIcicle_c`: 19 functions.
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
pub unsafe fn da_en_icicle_execute_state_parent_wait(actor: usize) {
    if crate::game::layouts::DaEnIcicle::at(actor as usize).unk_5ec() == 0 {
        platform::in_frame(crate::platform::rel(0x80A7_E720u32), || fn_80a7e720(actor, crate::game::layouts::DaEnIcicle::at(actor as usize).unk_618() as i32));
    } else if crate::game::layouts::DEn::at(actor as usize).timer_0() == 0
        && call1(crate::platform::rel(FN_80A7E640), actor as u32) != 0
    {
        let vtable = platform::read_u32(actor + crate::game::layouts::DaEnIcicle::OFFSET_VPTR) as usize;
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
pub unsafe fn da_en_icicle_initialize_state_parent_child_del(actor: usize) {
    let effect = call1(FN_80162D00, crate::game::layouts::DaEnIcicle::at(actor as usize).unk_5ec()) as usize;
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
pub unsafe fn da_en_icicle_execute_state_parent_child_del(actor: usize) {
    let effect = crate::game::layouts::DaEnIcicle::at(actor as usize).unk_5ec();
    if effect != 0 && call1(FN_80162D00, effect) == 0 {
        crate::game::layouts::DaEnIcicle::at(actor as usize).set_unk_5ec(0);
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
pub unsafe fn da_en_icicle_execute_state_parent_create_wait(actor: usize) {
    if crate::game::layouts::DEn::at(actor as usize).timer_0() == 0 {
        crate::game::layouts::DaEnIcicle::at(actor as usize).set_unk_618(1);
        platform::in_frame(crate::platform::rel(0x80A7_E720u32), || fn_80a7e720(actor, 1));
        crate::game::layouts::DEn::at(actor as usize).set_timer_0(0xF0);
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
pub unsafe fn da_en_icicle_execute_state_anm_wait(this: usize) {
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
pub unsafe fn da_en_icicle_execute_state_vibration(this: usize) {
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
pub unsafe fn da_en_icicle_execute_state_down_move(this: usize) {
    let sub_object = crate::game::layouts::DaEnIcicle::at(this as usize).unk_548() as usize;
    let _ = call1(
        platform::read_u32(sub_object + 0x1C) as usize,
        (this + 0x548) as u32,
    );

    let _ = call1(W136_FN_8006CDE0, this as u32);
    let _ = call1(W136_FN_800955F0, this as u32);
    if call1(W136_FN_80072BC0, (this + 0x1EC) as u32) != 0 {
        platform::in_frame(crate::platform::rel(0x80A7_E780u32), || fn_80a7e780(this));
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
pub unsafe fn da_en_icicle_execute_state_down_wait(this: usize) {
    if crate::game::layouts::DaEnIcicle::at(this as usize).unk_61c() != 0 {
        w134_class_slot2(this, 0xD4, crate::platform::rel(W138_TOKEN_80B73338));
    }
    // observed: the thunk at 0x80A7E630 is `addi r3,r3,0x5FC` + `b 0x800944C0`;
    // r3 is r31 (the incoming `this`), not the virtual call's result.
    call1(crate::platform::rel(W135_FN_80A7E630), this as u32);
}


/// Registers the eight `daEnIcicle_c` states.
///
/// States, in link order: `ParentWait`, `ParentChild`, `ParentCreate`,
/// `ParentDelete`, `AnmWait`, `DownWait`, `Vibration`, `DownMove`. All eight
/// share vtable `0x80B4D6F8` and callback `0x80A7F570`.
///
/// # Original
/// - Ghidra: `FUN_80a7ef40` at `0x80A7EF40` (1,576 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7ef40_FUN_80a7ef40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates eight `fState` records and link nodes; pushes each onto the global
/// state list.
///
/// # Safety
/// Writable BSS and data; parameter blocks and names must be readable.
///
/// # Confidence
/// high - eight distinct `daEnIcicle_c::StateID_*` strings.
pub unsafe fn register_icicle_states() {
    register_state(
        crate::platform::rel(0x80B7_31A8),
        crate::platform::rel(0x80B7_31B8),
        crate::platform::rel(0x80B4_D5E0),
        crate::platform::rel(0x80B4_D6F8),
        crate::platform::rel(0x80B4_D4C0),
        crate::platform::rel(0x80A7_F570),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_31E8),
        crate::platform::rel(0x80B7_31F8),
        crate::platform::rel(0x80B4_D604),
        crate::platform::rel(0x80B4_D6F8),
        crate::platform::rel(0x80B4_D4E4),
        crate::platform::rel(0x80A7_F570),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_3228),
        crate::platform::rel(0x80B7_3238),
        crate::platform::rel(0x80B4_D62C),
        crate::platform::rel(0x80B4_D6F8),
        crate::platform::rel(0x80B4_D508),
        crate::platform::rel(0x80A7_F570),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_3268),
        crate::platform::rel(0x80B7_3278),
        crate::platform::rel(0x80B4_D658),
        crate::platform::rel(0x80B4_D6F8),
        crate::platform::rel(0x80B4_D52C),
        crate::platform::rel(0x80A7_F570),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_32A8),
        crate::platform::rel(0x80B7_32B8),
        crate::platform::rel(0x80B4_D678),
        crate::platform::rel(0x80B4_D6F8),
        crate::platform::rel(0x80B4_D550),
        crate::platform::rel(0x80A7_F570),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_32E8),
        crate::platform::rel(0x80B7_32F8),
        crate::platform::rel(0x80B4_D698),
        crate::platform::rel(0x80B4_D6F8),
        crate::platform::rel(0x80B4_D574),
        crate::platform::rel(0x80A7_F570),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_3328),
        crate::platform::rel(0x80B7_3338),
        crate::platform::rel(0x80B4_D6B8),
        crate::platform::rel(0x80B4_D6F8),
        crate::platform::rel(0x80B4_D598),
        crate::platform::rel(0x80A7_F570),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_3368),
        crate::platform::rel(0x80B7_3378),
        crate::platform::rel(0x80B4_D6D8),
        crate::platform::rel(0x80B4_D6F8),
        crate::platform::rel(0x80B4_D5BC),
        crate::platform::rel(0x80A7_F570),
        None,
    );
}

// ---------------------------------------------------------------------------
// 12b. `daEnIcicle_c` helpers and the `kuribo_iga` model binder.
// ---------------------------------------------------------------------------

/// Common state-machine callback installed by every `daEnIcicle_c` state.
///
/// Calls `0x8015F800(state, 0)` and, when `mode` is positive, the second
/// engine callback `0x802B9280`. The state pointer is returned unchanged.
/// This is byte-for-byte the same shape as [`fn_80ab4fc0`] but belongs to a
/// different class, so it keeps its own address-based name.
///
/// # Original
/// - Ghidra: `FUN_80a7f570` at `0x80A7F570` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7f570_FUN_80a7f570.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` object (may be null).
/// * `mode` - positive values request the second call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Two engine callbacks; the second only for a positive `mode`.
///
/// # Safety
/// `state` must be a valid state object or null.
///
/// # Confidence
/// high - the guard, the two calls and the `> 0` test are explicit.
pub unsafe fn s_f_state_virtual_id_da_en_icicle_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(0x8015_F800, state as u32, 0);
        if mode > 0 {
            call1(0x802B_9280, state as u32);
        }
    }
    state
}

/// Spawns effect `0x153` for the actor and stores the returned handle.
///
/// The packed third argument is `(mode << 24) | 0x10000000 | actor[+4]`. The
/// spawn also receives the position at `+0xAC` and the flag byte at `+0x38F`.
/// On success the first word of the result is copied to `+0x5EC`.
///
/// # Original
/// - Ghidra: `FUN_80a7e720` at `0x80A7E720` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7e720_FUN_80a7e720.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the flags at `+4`, position `+0xAC` and handle slot
///   at `+0x5EC`.
/// * `mode` - high byte of the packed effect argument.
///
/// # Side effects
/// Spawns one effect and may write `+0x5EC`.
///
/// # Safety
/// The effect manager and the actor must be valid.
///
/// # Confidence
/// high - the packed argument and guarded store are explicit.
pub unsafe fn fn_80a7e720(actor: usize, mode: i32) {
    let flags = platform::read_u32(actor + 4);
    let packed = ((mode as u32) << 24) | 0x1000_0000 | flags;
    let effect = call6(
        FN_80064680,
        0x153,
        actor as u32,
        packed,
        (actor + 0xAC) as u32,
        0,
        platform::read_u8(actor + 0x38F) as u32,
    ) as usize;
    if effect != 0 {
        platform::write_u32(actor + 0x5EC, platform::read_u32(effect));
    }
}

/// Allocates and constructs one `daEnIcicle_c` actor (size `0x628`).
///
/// The constructor installs class vtable `0x80B4D228`, a model at `+0x528`,
/// an animation holder at `+0x548`, the `0x80B330E0` holder at `+0x588`, and
/// the `0x803295D8`/`0x80329578` sub-object at `+0x5C0`. The intermediate
/// `0x803295D8` store is kept because a base constructor may observe it.
///
/// # Original
/// - Ghidra: `FUN_80a7dcf0` at `0x80A7DCF0` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7dcf0_FUN_80a7dcf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or `0` on allocation failure.
///
/// # Side effects
/// Allocates heap memory and runs the base constructors.
///
/// # Safety
/// Same requirements as [`alloc_crasher_actor`].
///
/// # Confidence
/// high - the size, vtables, offsets and sub-object setup are explicit; the
/// class label comes from the `daEnIcicle_c` state table at `0x80A7EF40`.
pub unsafe fn da_en_icicle_c_class_init() -> usize {
    let actor = call1(FN_801628C0, 0x628) as usize;
    if actor != 0 {
        call1(FN_80094E80, actor as u32);
        platform::write_u32(actor + 0x60, crate::platform::rel(DAT_80B4D228) as u32);
        call1(FN_80069020, (actor + 0x528) as u32);
        platform::write_u32(actor + 0x544, 0);
        call1(FN_80169CD0, (actor + 0x548) as u32);
        call1(FN_80168D10, (actor + 0x588) as u32);
        platform::write_u32(actor + 0x588, crate::platform::rel(DAT_80B330E0) as u32);
        platform::write_u32(actor + 0x5C0, DAT_803295D8);
        platform::write_u32(actor + 0x5C4, 0);
        platform::write_u32(actor + 0x5C8, 0);
        call1(FN_8016A5E0, (actor + 0x5CC) as u32);
        platform::write_u32(actor + 0x5C0, DAT_80329578 as u32);
        platform::write_u32(actor + 0x5E8, 0);
    }
    actor
}

/// `daEnIcicle_c` contact callback: forwards to the other actor's vtable.
///
/// The contact record's `+4` word is the other actor. When non-zero, vtable
/// slot `+0x3F0` is queried and, if it returns zero, slot `+0x3F4` is called
/// with `(other, self, 0)`.
///
/// # Original
/// - Ghidra: `FUN_80a7e190` at `0x80A7E190` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7e190_FUN_80a7e190.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the Icicle receiving the contact.
/// * `contact` - contact record; `+4` is the other actor.
///
/// # Side effects
/// May run two virtual methods on the other actor.
///
/// # Safety
/// `contact + 4` must point at a live actor when non-zero.
///
/// # Confidence
/// high - the null guard, both vtable slots and the argument order are
/// explicit.
pub unsafe fn fn_80a7e190(actor: usize, contact: usize) {
    let other = platform::read_u32(contact + 4) as usize;
    if other != 0 {
        let vtable = platform::read_u32(other + 0x60) as usize;
        if call1(platform::read_u32(vtable + 0x3F0) as usize, other as u32) == 0 {
            // the listing re-reads the vtable word (0x80A7E1D0).
            let vtable = platform::read_u32(other + 0x60) as usize;
            call3(
                platform::read_u32(vtable + 0x3F4) as usize,
                other as u32,
                actor as u32,
                0,
            );
        }
    }
}

/// Loads the `obj_turara_rakka` model and binds its animation sets.
///
/// The body initialises the model holder at `+0x528`, allocates
/// `obj_turara_rakka`/`g3d/obj_turara_rakka.brres`, selects the body,
/// `rakka_anim_S` and damage clips by the variant at `+0x610`, binds the two
/// animation holders at `+0x548` and `+0x5C0`, applies blend `1.0`, and
/// finishes the model setup.
///
/// # Original
/// - Ghidra: `FUN_80a7e3b0` at `0x80A7E3B0` (436 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7e3b0_FUN_80a7e3b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - Icicle actor with the variant at `+0x610`.
///
/// # Side effects
/// Allocates/loads one model and rebinds three animation sets.
///
/// # Safety
/// The model/animation holders and the global at `0x8042A038` must be valid,
/// and the variant must index the three clip tables.
///
/// # Confidence
/// high - the model name, path, variant indexing and every bind call are
/// explicit.
pub unsafe fn fn_80a7e3b0(actor: usize) {
    call5(
        FN_800690C0,
        (actor + 0x528) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );
    let model = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(STR_OBJ_TURARA_RAKKA_80B4D1BC) as u32,
        crate::platform::rel(STR_G3D_TURARA_RAKKA_80B4D1A0) as u32,
    ) as usize;
    platform::write_u32(actor + 0x544, model as u32);

    let variant = platform::read_i32(actor + 0x610) as usize;
    let body_clip = call2(
        FN_80239E30,
        (actor + 0x544) as u32,
        platform::read_u32(crate::platform::rel(PTR_TURARA_RAKKA_BODY_80B4D170) + variant * 4),
    ) as usize;
    let mut body_slot = crate::platform::GuestLocal::new( [body_clip as u32]);
    call6(
        FN_80169D90,
        (actor + 0x548) as u32,
        body_slot.as_mut_ptr() as u32,
        (actor + 0x528) as u32,
        0x224,
        1,
        0,
    );
    call1(FN_80064BF0, (actor + 0x548) as u32);

    let anim_clip = call2(
        FN_8023A0B0,
        (actor + 0x544) as u32,
        platform::read_u32(crate::platform::rel(PTR_TURARA_RAKKA_ANIM_80B4D190) + variant * 4),
    ) as usize;
    let mut first_slot = crate::platform::GuestLocal::new( [body_clip as u32]);
    let mut second_slot = crate::platform::GuestLocal::new( [anim_clip as u32]);
    call5(
        FN_801650D0,
        (actor + 0x588) as u32,
        first_slot.as_mut_ptr() as u32,
        second_slot.as_mut_ptr() as u32,
        (actor + 0x528) as u32,
        0,
    );
    let mut anim_slot = crate::platform::GuestLocal::new( [anim_clip as u32]);
    call4(
        FN_801651F0,
        (actor + 0x588) as u32,
        (actor + 0x548) as u32,
        anim_slot.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        FN_80169F80,
        platform::read_f32(crate::platform::rel(DAT_80B2E248)) as f64,
        (actor + 0x548) as u32,
        (actor + 0x588) as u32,
    );

    let damage_clip = call2(
        FN_8023A270,
        (actor + 0x544) as u32,
        platform::read_u32(crate::platform::rel(PTR_TURARA_RAKKA_DAMAGE_80B4D198) + variant * 4),
    ) as usize;
    let mut first_slot = crate::platform::GuestLocal::new( [body_clip as u32]);
    let mut second_slot = crate::platform::GuestLocal::new( [damage_clip as u32]);
    call6(
        FN_80167420,
        (actor + 0x5C0) as u32,
        first_slot.as_mut_ptr() as u32,
        second_slot.as_mut_ptr() as u32,
        (actor + 0x528) as u32,
        0,
        1,
    );
    let mut damage_slot = crate::platform::GuestLocal::new( [damage_clip as u32]);
    call5(
        FN_80167800,
        (actor + 0x5C0) as u32,
        (actor + 0x548) as u32,
        damage_slot.as_mut_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        FN_80169F80,
        platform::read_f32(crate::platform::rel(DAT_80B2E248)) as f64,
        (actor + 0x548) as u32,
        (actor + 0x5C0) as u32,
    );
    call3_f64(
        FN_80167B20,
        platform::read_f32(crate::platform::rel(DAT_80B2E24C)) as f64,
        (actor + 0x5C0) as u32,
        0,
    );
    call1(FN_800690E0, (actor + 0x528) as u32);
}

/// Spawns the two break effects, plays sound `0x2DA`, and retires the actor.
///
/// The effect centre is 12/24 units above the actor on the low variant and
/// 20/40 units above it otherwise. `Wm_ob_cmnboxgrain` uses scale `0.4` on all
/// axes, `Wm_ob_cmnicekira` uses no scale, and a third short-lived effect is
/// spawned from the lower point. The sound request uses the upper point. The
/// vertical speed at `+0xEC` is cleared before [`FN_80162510`] retires the
/// actor.
///
/// # Original
/// - Ghidra: `FUN_80a7e780` at `0x80A7E780` (316 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7e780_FUN_80a7e780.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - Icicle actor; variant word at `+0x610` selects the offsets.
///
/// # Side effects
/// Spawns three effects, one sound, writes `+0xEC`, and retires the actor.
///
/// # Safety
/// The effect/sound managers and the actor must be valid.
///
/// # Confidence
/// high - both position structures, the variant branch and every call are
/// explicit; the constants are read from the REL image.
pub unsafe fn fn_80a7e780(actor: usize) {
    let x = platform::read_f32(actor + 0xAC);
    let y = platform::read_f32(actor + 0xB0);
    let z = platform::read_f32(actor + 0xB4);
    let (upper_offset, centre_offset) = if platform::read_u32(actor + 0x610) == 0 {
        (
            platform::read_f32(crate::platform::rel(DAT_80B2E274)),
            platform::read_f32(crate::platform::rel(DAT_80B2E270)),
        )
    } else {
        (
            platform::read_f32(crate::platform::rel(DAT_80B2E27C)),
            platform::read_f32(crate::platform::rel(DAT_80B2E278)),
        )
    };
    let mut upper_point = crate::platform::GuestLocal::new( [x, y - upper_offset, z]);
    let mut lower_point = crate::platform::GuestLocal::new( [x, y - centre_offset, z]);
    let mut scale = crate::platform::GuestLocal::new( [
        platform::read_f32(crate::platform::rel(DAT_80B2E280)),
        platform::read_f32(crate::platform::rel(DAT_80B2E280)),
        platform::read_f32(crate::platform::rel(DAT_80B2E280)),
    ]);

    call5(
        FN_8016C890,
        crate::platform::rel(STR_WM_OB_CMNBOXGRAIN_80B4D200) as u32,
        0,
        upper_point.as_mut_ptr() as u32,
        0,
        scale.as_mut_ptr() as u32,
    );
    call5(
        FN_8016C890,
        crate::platform::rel(STR_WM_OB_CMNICEKIRA_80B4D214) as u32,
        0,
        upper_point.as_mut_ptr() as u32,
        0,
        0,
    );
    call4(
        FN_80092830,
        platform::read_u32(DAT_80429EE8),
        lower_point.as_mut_ptr() as u32,
        3,
        0xFFFF_FFFF,
    );

    let mut sound_point = crate::platform::GuestLocal::new( [0u32; 4]);
    call2(
        FN_8006A4B0,
        sound_point.as_mut_ptr() as u32,
        upper_point.as_ptr() as u32,
    );
    call4(
        FN_80198C30,
        platform::read_u32(DAT_80429D60),
        0x2DA,
        sound_point.as_ptr() as u32,
        0,
    );

    platform::write_u32(actor + 0xEC, platform::read_u32(crate::platform::rel(DAT_80B2E24C)));
    call1(FN_80162510, actor as u32);
}

/// Tests whether some live player sits within `64.0` of the actor on `x`.
///
/// # Original
/// - Ghidra: `FUN_80a7e640` at `0x80A7E640` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7e640_FUN_80a7e640.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; only `+0xAC` (`x`) is read.
///
/// # Returns
/// `1` for the first present player within the band, otherwise `0`.
///
/// # Side effects
/// None beyond the four `0x8005F900` lookups.
///
/// # Safety
/// The player table must be initialised.
///
/// # Confidence
/// high - the mask byte, the `1,2,4,8` ladder, the single `x` comparison and
/// the `64.0` bound are literal; the `+0xB0`/`+0xB4` copies are dead stack
/// words and are not reproduced.
pub unsafe fn fn_80a7e640(this: usize) -> u32 {
    let mask = platform::read_u8(W134_MASK_80429CA8) as u32;
    let limit = read_f32(crate::platform::rel(W134_DAT_80B2E1E0));
    let mut bit: u32 = 1;
    let mut i: u32 = 0;
    loop {
        // observed: the mask byte is only bit-tested, so its shipped value is
        // not needed for a byte-exact port.
        if (mask & bit) != 0 {
            let player = call1(W134_FN_8005F900, i) as usize;
            if player != 0 {
                let dx = read_f32(player + 0xAC) - crate::game::layouts::DBaseActor::at(this as usize).pos().x();
                // observed: `fcmpo` + `cror` + `bne` is "greater than", so an
                // unordered difference continues the scan.
                if dx.abs() <= limit {
                    return 1;
                }
            }
        }
        i += 1;
        bit = (bit << 1) & 0xFE;
        if i > 3 {
            return 0;
        }
    }
}

/// Tail-calls `0x800944C0` on the `+0x5FC` sub-object.
///
/// # Original
/// - Ghidra: `FUN_80a7e630` at `0x80A7E630` (8 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7e630_FUN_80a7e630.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x5FC` is forwarded as the callee's `r3`.
///
/// # Side effects
/// Calls `0x800944C0(this + 0x5FC)`.
///
/// # Safety
/// The actor and its `+0x5FC` sub-object must be live.
///
/// # Confidence
/// medium - word-identical to [`fn_80a12110`] except for the `0x5FC` offset and
/// the same import addend; the callee's role is not established.
pub unsafe fn fn_80a7e630(this: usize) {
    let _ = call1(W140_FN_800944C0, (this + 0x5FC) as u32);
}

// --- 131b.15 `0x80A7F690` 48-byte state-destructor forwarder ----------------

/// Forwards one state object's destructor through the `0x802DCBFC` stub.
///
/// `interface_call` models the hidden-`r12` this-adjustment from the
/// `addi r12,r5,K` offset in the body.
///
/// # Original
/// - Ghidra: `FUN_80a7f690` at `0x80A7F690` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7f690_FUN_80a7f690.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn s_f_state_id_da_en_icicle_execute_state(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

// --- 131b.16 `0x80A7F6C0` 48-byte state-destructor forwarder ----------------

/// Forwards one state object's destructor through the `0x802DCBFC` stub.
///
/// Identical to [`s_f_state_id_da_en_icicle_execute_state`]: the same 48-byte pattern with a
/// hidden-`r12` this-adjustment modelled by `interface_call`.
///
/// # Original
/// - Ghidra: `FUN_80a7f6c0` at `0x80A7F6C0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7f6c0_FUN_80a7f6c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn s_f_state_id_da_en_icicle_finalize_state(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
