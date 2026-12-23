//! `daEnTogeTekkyu_c`: 22 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Fall step A: integrates the vertical speed and switches to the landed
/// descriptor when the ground probe reports a hit.
///
/// While the `+0x556` flag is clear the body runs the shared per-frame update,
/// adds `+0xEC` to the y position and clears the vertical speed on contact;
/// otherwise it enters `0x80B78DB8` immediately.
///
/// # Original
/// - Ghidra: `FUN_80b13c30` at `0x80B13C30` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b13c30_FUN_80b13c30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `iron_ball` actor.
///
/// # Side effects
/// Writes `+0xB0` and `+0xEC`, and may switch state.
///
/// # Safety
/// The `+0x1EC` probe and the class vtable must be valid.
///
/// # Confidence
/// medium - every store and branch is literal; the `+0x556` flag's role is
/// inferred from the sibling steps.
pub unsafe fn fn_80b13c30(actor: usize) {
    if platform::read_u8(actor + 0x556) == 0 {
        call1(FN_8006CDE0, actor as u32);
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + crate::game::layouts::DBaseActor::at(actor as usize).speed().y());
        if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B32120)));
        }
    } else {
        switch_state(actor, crate::platform::rel(DESC_80B78DB8));
    }
}

/// Fall step B: integrates the vertical speed, applies the `-0.5` damping and
/// clamps it to `2.0` on contact, then enters `0x80B78DB8`.
///
/// # Original
/// - Ghidra: `FUN_80b13ce0` at `0x80B13CE0` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b13ce0_FUN_80b13ce0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `iron_ball` actor.
///
/// # Side effects
/// Writes `+0xB0`, `+0xEC` and may switch state.
///
/// # Safety
/// The `+0x1EC` probe and the class vtable must be valid.
///
/// # Confidence
/// medium - the multiply, the clamp and the switch are literal; the call to
/// `0x8006CDE0` prints no argument in the export.
pub unsafe fn fn_80b13ce0(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + crate::game::layouts::DBaseActor::at(actor as usize).speed().y());

    if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
        let limit = read_f32(crate::platform::rel(DAT_80B3218C));
        let mut speed = crate::game::layouts::DBaseActor::at(actor as usize).speed().y() * read_f32(crate::platform::rel(DAT_80B32188));
        if limit < speed {
            speed = limit;
        }
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(speed);
        switch_state(actor, crate::platform::rel(DESC_80B78DB8));
    }
}

/// Idle/release step: while the `+0x556` flag is set, advances the `+0x148`
/// animation object and enters `0x80B78DB8`.
///
/// # Original
/// - Ghidra: `FUN_80b13db0` at `0x80B13DB0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b13db0_FUN_80b13db0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `iron_ball` actor.
///
/// # Side effects
/// Advances the animation object and may switch state.
///
/// # Safety
/// The `+0x148` object and the class vtable must be valid.
///
/// # Confidence
/// medium - the guard, the call and the switch are literal; the flag's role
/// is inferred from the sibling steps.
pub unsafe fn fn_80b13db0(actor: usize) {
    if platform::read_u8(actor + 0x556) != 0 {
        call1(FN_8008C330, (actor + 0x148) as u32);
        switch_state(actor, crate::platform::rel(DESC_80B78DB8));
    }
}

/// Main per-frame handler of the `iron_ball` actor.
///
/// Runs the shared updates, then the landing/rotation state machine:
/// the `+0x550` model handle and `+0x554` latch control the landing smoke,
/// `+0x348` tracks the side, `+0x274` carries the contact mask and `+0xEC`
/// the vertical speed. Descriptor changes go to `0x80B78DB8`; the yaw is
/// advanced by [`fn_80b13a60`] and the two effects by [`fn_80b13950`] and
/// [`fn_80b138e0`].
///
/// # Original
/// - Ghidra: `FUN_80b13e60` at `0x80B13E60` (652 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b13e60_FUN_80b13e60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `iron_ball` actor.
///
/// # Side effects
/// Many writes to the motion, side and animation fields, two effects and one
/// sound, plus the `+0x208` probe pointer swap.
///
/// # Safety
/// The `+0x1EC` probe, the class vtable and the effect manager
/// `0x80429D60` must be valid.
///
/// # Confidence
/// medium - every call, mask and table is literal; the state roles and the
/// `+0x208` pointer swap are inferred.
pub unsafe fn fn_80b13e60(actor: usize) {
    call1(FN_8006CD90, actor as u32);
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    let previous = call1(FN_80070CB0, (actor + 0x1EC) as u32);
    platform::write_u32(actor + 0x550, previous);
    call1(FN_80072BC0, (actor + 0x1EC) as u32);

    if platform::read_u8(actor + 0x554) != 0 {
        // observed: the comma expression runs 0x800957B0 unconditionally,
        // then tests +0xEC.
        call4_f64x3(
            FN_800957B0,
            read_f32(crate::platform::rel(DAT_80B32194)) as f64,
            read_f32(crate::platform::rel(DAT_80B32118)) as f64,
            read_f32(crate::platform::rel(DAT_80B32180)) as f64,
            actor as u32,
        );
        if crate::game::layouts::DBaseActor::at(actor as usize).speed().y() != read_f32(crate::platform::rel(DAT_80B32120)) {
            platform::write_u8(actor + 0x554, 0);
        }
    }

    let zero = read_f32(crate::platform::rel(DAT_80B32120));
    if !(crate::game::layouts::DBaseActor::at(actor as usize).pos().x() - crate::game::layouts::DBaseActor::at(actor as usize).prev_pos().x() >= zero) {
        crate::game::layouts::DActor::at(actor as usize).set_facing(1);
    } else {
        crate::game::layouts::DActor::at(actor as usize).set_facing(0);
    }

    if call1(FN_80070CB0, (actor + 0x1EC) as u32) == 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).set_accel(zero);
    } else {
        if platform::read_u32(actor + 0x550) == 0 {
            platform::in_frame(crate::platform::rel(0x80B1_3950u32), || fn_80b13950(actor));
            let amount = fn_80b13a10(actor) as i16 as i32 as u32;
            let mut position = crate::platform::GuestLocal::new( [0u8; 16]);
            call2(FN_8006A4B0, position.as_mut_ptr() as u32, (actor + 0xAC) as u32);
            call5(
                FN_80198FC0,
                platform::read_u32(DAT_80429D60),
                0x2D4,
                position.as_mut_ptr() as u32,
                amount,
                0,
            );
            platform::write_u8(actor + 0x554, 1);
        }

        if crate::game::layouts::DBaseActor::at(actor as usize).speed().x() != zero {
            platform::in_frame(crate::platform::rel(0x80B1_38E0u32), || fn_80b138e0(actor));
        }

        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(zero);
        platform::in_frame(crate::platform::rel(0x80B1_3840u32), || fn_80b13840(actor));
    }

    if (crate::game::layouts::DActor::at(actor as usize).unk_34a() & 4) == 0 {
        if call2(
            FN_8006EF40,
            (actor + 0x1EC) as u32,
            crate::game::layouts::DActor::at(actor as usize).bc().unk_88(),
        ) != 0
        {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(zero);
        }
    } else {
        let mut probe = crate::platform::GuestLocal::new( [zero, read_f32(crate::platform::rel(DAT_80B32118)), zero]);
        crate::game::layouts::DActor::at(actor as usize).bc().set_unk_1c(probe.as_mut_ptr() as u32);
        if call2(
            FN_8006EF40,
            (actor + 0x1EC) as u32,
            crate::game::layouts::DActor::at(actor as usize).bc().unk_88(),
        ) != 0
        {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(zero);
        }
        crate::game::layouts::DActor::at(actor as usize).bc().set_unk_1c((actor + 0xE8) as u32);
    }

    call2(FN_8006FA40, (actor + 0x1EC) as u32, 0);

    let side = crate::game::layouts::DActor::at(actor as usize).facing();
    // observed: the byte is always 0 or 1; the mask below mirrors the PPC
    // `slw` five-bit shift count.
    if (crate::game::layouts::DActor::at(actor as usize).bc().unk_88() & (0x15u32 << (side & 0x1F))) != 0 {
        if call1(FN_80070CB0, (actor + 0x1EC) as u32) != 0 {
            platform::write_u8(actor + 0x554, 1);
        }
        crate::game::layouts::DActor::at(actor as usize).set_facing(side ^ 1);
        fn_80b13a00();
        platform::in_frame(crate::platform::rel(0x80B1_37A0u32), || fn_80b137a0(actor));
    }

    fn_80b13a60(actor);

    if crate::game::layouts::DBaseActor::at(actor as usize).speed().x() != zero {
        let amount = fn_80b13a10(actor) as i16 as i32 as u32;
        let first_word = platform::read_u32(actor);
        let mut position = crate::platform::GuestLocal::new( [0u8; 16]);
        call2(FN_8006A4B0, position.as_mut_ptr() as u32, (actor + 0xAC) as u32);
        call6(
            FN_801995A0,
            platform::read_u32(DAT_80429D60),
            0x2D3,
            first_word,
            position.as_mut_ptr() as u32,
            amount,
            0,
        );
    }
}


/// Registers the four `daEnTogeTekkyu_c` states: `Wait`, `Move`, `Waki`
/// (spawn/wake) and `InIceL` (truncated in-ice). All use vtable `0x80B6947C`
/// and callback `0x80B14560`.
///
/// # Original
/// - Ghidra: `FUN_80b14220` at `0x80B14220` (824 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b14220_FUN_80b14220.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates four `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data and readable parameter blocks/name strings.
///
/// # Confidence
/// high - four distinct `daEnTogeTekkyu_c::StateID_*` strings.
pub unsafe fn register_toge_tekkyu_states() {
    register_state(
        crate::platform::rel(0x80B7_8D68),
        crate::platform::rel(0x80B7_8D78),
        crate::platform::rel(0x80B6_93F8), // StateID_Wait
        crate::platform::rel(0x80B6_947C),
        crate::platform::rel(0x80B6_9368),
        crate::platform::rel(0x80B1_4560),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_8DA8),
        crate::platform::rel(0x80B7_8DB8),
        crate::platform::rel(0x80B6_9418), // StateID_Move
        crate::platform::rel(0x80B6_947C),
        crate::platform::rel(0x80B6_938C),
        crate::platform::rel(0x80B1_4560),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_8DE8),
        crate::platform::rel(0x80B7_8DF8),
        crate::platform::rel(0x80B6_9438), // StateID_Waki
        crate::platform::rel(0x80B6_947C),
        crate::platform::rel(0x80B6_93B0),
        crate::platform::rel(0x80B1_4560),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_8E28),
        crate::platform::rel(0x80B7_8E38),
        crate::platform::rel(0x80B6_9458), // StateID_InIceL (truncated)
        crate::platform::rel(0x80B6_947C),
        crate::platform::rel(0x80B6_93D4),
        crate::platform::rel(0x80B1_4560),
        None,
    );
}

/// `daEnTogeTekkyu_c` state callback.
///
/// Installed by [`register_toge_tekkyu_states`] at `0x80B14220`.
///
/// # Original
/// - Ghidra: `FUN_80b14560` at `0x80B14560` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b14560_FUN_80b14560.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` object; may be null.
/// * `mode` - positive values request the second engine call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and optionally `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a valid state object.
///
/// # Confidence
/// high - the callback shape is identical to the other translated tables.
pub unsafe fn fn_80b14560(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Allocates and constructs one `iron_ball` actor (size `0x698`).
///
/// Installs class vtable `0x80B690E8`, initialises the model holder at
/// `+0x524`, the motion/animation holder at `+0x544` and the polymorphic
/// helper at `+0x55C`, then stores the helper's temporary vtable
/// `0x8032989C` and calls its `+0x98` slot.
///
/// # Original
/// - Ghidra: `FUN_80b12f80` at `0x80B12F80` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b12f80_FUN_80b12f80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 if the allocator failed.
///
/// # Side effects
/// Allocates `0x698` bytes and runs three sub-object constructors.
///
/// # Safety
/// The allocator and every constructor must be callable; the returned object
/// must not be used before this function completes.
///
/// # Confidence
/// high - allocation size, vtable and every sub-object offset are explicit.
pub unsafe fn fn_80b12f80() -> usize {
    let base = call1(FN_801628C0, 0x698) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + 0x60, crate::platform::rel(VT_IRON_BALL) as u32);
        call1(FN_80069020, (base + 0x524) as u32);
        platform::write_u32(base + 0x540, 0);
        call1(FN_8016A2F0, (base + 0x544) as u32);
        platform::write_u8(base + 0x556, 1);
        call1(FN_802D7AA0, (base + 0x55C) as u32);
        platform::write_u32(base + 0x670, 0);
        platform::write_u32(base + 0x674, 0);
        platform::write_u8(base + 0x678, 0);
        platform::write_u8(base + 0x679, 0);
        platform::write_u32(base + 0x67C, 0);
        platform::write_u32(base + 0x680, 0);
        platform::write_u32(base + 0x55C, VT_8032989C as u32);
        let vtable = platform::read_u32(base + 0x55C) as usize;
        call1(
            platform::read_u32(vtable + 0x98) as usize,
            (base + 0x55C) as u32,
        );
    }
    base
}

/// Spawn initialiser of the `iron_ball` actor.
///
/// The actor is the incoming `r3`. The spawn is validated by
/// [`fn_80b13220`] and rejected through `0x80162510`;
/// otherwise [`fn_80b13300`] fixes the side byte at `+0x348`,
/// [`fn_80b13370`] builds the model holder and the body seeds the motion and
/// scale words, installs the `+0x148` and `+0x1EC` helpers, and enters one of
/// the four state descriptors from the spawn flags at `+0x04`.
///
/// # Original
/// - Ghidra: `FUN_80b13040` at `0x80B13040` (480 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b13040_FUN_80b13040.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   two `_restgpr_27` epilogue calls (`0x802DCDC0`). The image reads the actor
///   from the incoming `r3` (`mr r27,r3`) and ends each path with `li r3,0` or
///   `li r3,1`, so that word is the return value.
///
/// # Arguments
/// * `actor` - the iron-ball actor; the incoming `r3`.
///
/// # Returns
/// `1` on a successful spawn, `0` when [`fn_80b13220`] rejects it.
///
/// # Side effects
/// Allocates the model, writes most motion/scale fields and calls one state
/// entry through the class vtable.
///
/// # Safety
/// `actor` must be live and the model archive at `0x8042A038` must be open.
///
/// # Confidence
/// medium - every call, mask and table index is literal; the meaning of the
/// `+0x338` word and of the model handle at `+0x550` is inferred.
pub unsafe fn fn_80b13040(actor: usize) -> u32 {
    // observed: the export prints `FUN_80b13300()` with no argument because
    // r3 still holds the actor; the Rust call below passes it explicitly.
    platform::in_frame(crate::platform::rel(0x80B1_3300u32), || fn_80b13300(actor));

    if platform::in_frame(crate::platform::rel(0x80B1_3220u32), || fn_80b13220(actor)) == 0 {
        call1(FN_80162510, actor as u32);
        return 0;
    }

    platform::in_frame(crate::platform::rel(0x80B1_3370u32), || fn_80b13370(actor));

    let one = read_f32(crate::platform::rel(DAT_80B32118));
    let zero = read_f32(crate::platform::rel(DAT_80B32120));
    let sixteen = read_f32(crate::platform::rel(DAT_80B32124));
    let thirty_two = read_f32(crate::platform::rel(DAT_80B32128));
    let height = read_f32(crate::platform::rel(DAT_80B3211C)) + read_f32(DAT_8042BB08);
    let extra = read_f32(DAT_8042BB0C);

    platform::write_u16(actor + 0x102, 0);
    write_f32(actor + 0xDC, one);
    write_f32(actor + 0xE0, one);
    write_f32(actor + 0xE4, one);
    write_f32(actor + 0x320, zero);
    write_f32(actor + 0x324, sixteen);
    write_f32(actor + 0x318, thirty_two);
    write_f32(actor + 0x31C, thirty_two);
    write_f32(actor + 0x338, extra);
    write_f32(actor + 0x33C, extra);
    write_f32(actor + 0x340, height);
    write_f32(actor + 0x344, height);

    call3(
        FN_8008C3E0,
        (actor + 0x148) as u32,
        actor as u32,
        crate::platform::rel(DAT_80B320D0) as u32,
    );
    platform::write_u8(actor + 0x1E6, 1);
    call1(FN_8008C330, (actor + 0x148) as u32);
    call5(
        FN_8006D090,
        (actor + 0x1EC) as u32,
        actor as u32,
        crate::platform::rel(DAT_80B320B0) as u32,
        crate::platform::rel(DAT_80B320A0) as u32,
        crate::platform::rel(DAT_80B320C0) as u32,
    );
    call1(FN_80072BC0, (actor + 0x1EC) as u32);

    let model = call1(FN_80070CB0, (actor + 0x1EC) as u32);
    platform::write_u32(actor + 0x550, model);
    let second = call1(FN_80070CB0, (actor + 0x1EC) as u32);
    platform::write_u8(actor + 0x554, (second == 0) as u8);

    let flags = platform::read_u32(actor + 4);
    if (flags >> 0x1C) & 1 == 0 {
        if (flags >> 0x1D) & 1 == 0 {
            let variant = ((flags >> 0x10) & 0xF) as u8;
            write_f32(actor + 0xB4, read_f32(crate::platform::rel(DAT_80B3212C)));
            platform::write_u8(actor + 0x555, variant);
            if variant == 0 {
                switch_state(actor, crate::platform::rel(DESC_80B78DB8));
            } else {
                switch_state(actor, crate::platform::rel(DESC_80B78D78));
            }
        } else {
            switch_state(actor, crate::platform::rel(DESC_80B78E38));
        }
    } else {
        write_f32(actor + 0xB4, read_f32(crate::platform::rel(DAT_80B3212C)));
        switch_state(actor, crate::platform::rel(DESC_80B78DF8));
    }

    1
}

/// Spawn predicate: rejects the spawn while the global input masks are active
/// and, for "forced" spawns, when the side byte does not match the probe.
///
/// # Original
/// - Ghidra: `FUN_80b13220` at `0x80B13220` (216 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b13220_FUN_80b13220.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - candidate spawn object carrying flags at `+0x04` and a side
///   byte at `+0x348`.
///
/// # Returns
/// `1` when the spawn may proceed, `0` when it must be discarded.
///
/// # Side effects
/// Reads the global input words and runs the spatial query `0x80064740`.
///
/// # Safety
/// The actor must be readable and the query helper callable.
///
/// # Confidence
/// medium - the two global checks and the `clz` side comparison are literal;
/// the side-byte role is inferred from the neighbouring handlers.
pub unsafe fn fn_80b13220(actor: usize) -> u32 {
    if platform::read_u8(DAT_80429D19) != 0 {
        let second = platform::read_u32(platform::read_u32(DAT_8042A078) as usize + 4) & platform::read_u32(DAT_80429D24);
        let first = platform::read_u32(platform::read_u32(DAT_8042A078) as usize) & platform::read_u32(DAT_80429D20);
        if second != 0 || first != 0 {
            return 0;
        }
    }

    let mut probe = crate::platform::GuestLocal::new( [0f32; 5]);
    if call2(
        FN_80064740,
        actor as u32,
        probe.as_mut_ptr() as u32,
    ) == 0
    {
        return 0;
    }

    if (platform::read_u32(actor + 4) >> 8) & 1 != 0 {
        // observed: clz( (0.0 <= x) ) >> 5 is 1 exactly when x < 0.0.
        let below = (probe[0] < read_f32(crate::platform::rel(DAT_80B32120))) as u8;
        if below != platform::read_u8(actor + 0x348) {
            return 0;
        }
    }

    1
}

/// Sets the side byte at `+0x348` from the spawn flags.
///
/// Flags `(flags >> 2) & 3` read `1`, `0`, or fall back to the spatial query
/// `0x80096240(actor, actor+0xAC)`.
///
/// # Original
/// - Ghidra: `FUN_80b13300` at `0x80B13300` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b13300_FUN_80b13300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - spawn object; flags at `+0x04`, position at `+0xAC`.
///
/// # Side effects
/// Writes `+0x348`.
///
/// # Safety
/// The actor must be readable and the query helper callable.
///
/// # Confidence
/// medium - the mask and the three arms are literal; the returned value's
/// exact side encoding is inferred from its use as a byte.
pub unsafe fn fn_80b13300(actor: usize) {
    let variant = (platform::read_u32(actor + 4) >> 4) & 3;
    if variant == 0 {
        platform::write_u8(actor + 0x348, 1);
    } else if variant == 1 {
        platform::write_u8(actor + 0x348, 0);
    } else {
        let result = call2(FN_80096240, actor as u32, (actor + 0xAC) as u32);
        platform::write_u8(actor + 0x348, result as u8);
    }
}

/// Binds `g3d/iron_ball.brres` and its `iron_ball` node to the actor.
///
/// Resets the model holder at `+0x524`, allocates the archive through
/// `0x800DF180`, looks up the node with `0x80239E30` and binds it through
/// `0x8016A3A0` into the holder at `+0x544`.
///
/// # Original
/// - Ghidra: `FUN_80b13370` at `0x80B13370` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b13370_FUN_80b13370.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `iron_ball` actor; model holder at `+0x524`.
///
/// # Side effects
/// Allocates resources and writes `+0x540` plus the `+0x544` holder.
///
/// # Safety
/// The archive manager at `0x8042A038` and both holders must be valid.
///
/// # Confidence
/// high - the asset strings, offsets and every call are explicit.
pub unsafe fn fn_80b13370(actor: usize) {
    call5(
        FN_800690C0,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let model = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(STR_IRON_BALL_80B690A8) as u32,
        crate::platform::rel(STR_G3D_IRON_BALL_80B69094) as u32,
    );
    platform::write_u32(actor + 0x540, model);

    let node = call2(
        FN_80239E30,
        (actor + 0x540) as u32,
        crate::platform::rel(STR_IRON_BALL_80B690A8) as u32,
    );
    let mut node_slot = crate::platform::GuestLocal::new( [node, 0, 0, 0]);
    call6(
        FN_8016A3A0,
        (actor + 0x544) as u32,
        node_slot.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0x20,
        1,
        0,
    );
    call1(FN_80064BF0, (actor + 0x544) as u32);
    call1(FN_800690E0, (actor + 0x524) as u32);
}

/// Contact predicate: reports whether the actor is touching something while
/// not already airborne.
///
/// Requires bit `4` of the contact byte at `+0x34A`, at least one of the six
/// contact bits `0x3C000000` in the `+0x274` mask, and the absence of the
/// airborne bit `0x40000000`.
///
/// # Original
/// - Ghidra: `FUN_80b135e0` at `0x80B135E0` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b135e0_FUN_80b135e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `iron_ball` actor.
///
/// # Returns
/// `1` when a contact is present, `0` otherwise.
///
/// # Side effects
/// None; two fields are read.
///
/// # Safety
/// The actor must be readable.
///
/// # Confidence
/// medium - the masks are literal; the named roles of both words are inferred
/// from the surrounding handlers.
pub unsafe fn fn_80b135e0(actor: usize) -> u32 {
    if (platform::read_u8(actor + 0x34A) & 4) != 0 {
        let mask = platform::read_u32(actor + 0x274);
        if (mask & 0x3C00_0000) != 0 && (mask & 0x4000_0000) == 0 {
            return 1;
        }
    }
    0
}

/// Impact responder: moves the actor onto the hit position, requests the hit
/// sound and installs the `+0x414` hit record.
///
/// The local position is the actor's position with `12.0` added to y and
/// `5500.0` in z. After `0x800954D0` writes it back, `0x80197F00` emits sound
/// `0x17B` and the class vtable slot `+0x98` runs. The nine-word hit block at
/// `+0x414..+0x432` is then filled from the `0x8042C2D0` and `0x80B321xx`
/// words.
///
/// # Original
/// - Ghidra: `FUN_80b13620` at `0x80B13620` (372 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b13620_FUN_80b13620.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `iron_ball` actor.
///
/// # Side effects
/// Moves the actor, emits one sound, may run one virtual method and writes
/// ten fields.
///
/// # Safety
/// The actor's vtable, the sound manager `0x80429D5C` and the constant tables
/// must be valid.
///
/// # Confidence
/// medium - every store, index and call is literal; the hit-record roles are
/// inferred from the shared `+0x414` layout used elsewhere in this file.
pub unsafe fn fn_80b13620(actor: usize) {
    let variant = call1(FN_800B2EE0, 2);

    let mut position = crate::platform::GuestLocal::new( [
        read_f32(actor + 0xAC),
        read_f32(crate::platform::rel(DAT_80B32150)) + read_f32(actor + 0xB0),
        read_f32(crate::platform::rel(DAT_80B32154)),
    ]);
    call2(FN_800954D0, actor as u32, position.as_mut_ptr() as u32);

    let mut probe = crate::platform::GuestLocal::new( [0u8; 16]);
    call2(FN_8006A4B0, probe.as_mut_ptr() as u32, (actor + 0xAC) as u32);
    call4(
        FN_80197F00,
        platform::read_u32(DAT_80429D5C),
        0x17B,
        probe.as_mut_ptr() as u32,
        0,
    );

    let vtable = platform::read_u32(actor + 0x60) as usize;
    call1(
        platform::read_u32(vtable + 0x98) as usize,
        actor as u32,
    );

    let kind = platform::read_u32(DAT_8042C1B0 + (variant & 1) as usize * 4);
    let low = platform::read_u32(DAT_8042C2D0);
    let mid = platform::read_u32(DAT_8042C2D4);
    let high = platform::read_u32(DAT_8042C2D8);

    platform::write_u8(actor + 0x432, 1);
    platform::write_u32(actor + 0x414, kind);
    platform::write_u32(actor + 0x418, mid);
    platform::write_u32(actor + 0x41C, high);
    platform::write_u32(actor + 0x420, low);
    platform::write_u32(actor + 0x424, platform::read_u32(crate::platform::rel(DAT_80B32140)));
    platform::write_u32(actor + 0x428, platform::read_u32(crate::platform::rel(DAT_80B32144)));
    platform::write_u32(actor + 0x42C, platform::read_u32(crate::platform::rel(DAT_80B32148)));
    platform::write_u8(actor + 0x430, (variant & 1) as u8);
    platform::write_u8(
        actor + 0x431,
        (platform::read_u32(crate::platform::rel(DAT_80B3214C)) >> 16) as u8,
    );
}

/// Bounce/deflect step: negates the pitch and the horizontal speed, then
/// emits the `0x2D4` effect with the speed-derived amount.
///
/// # Original
/// - Ghidra: `FUN_80b137a0` at `0x80B137A0` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b137a0_FUN_80b137a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `iron_ball` actor.
///
/// # Side effects
/// Writes `+0xF4`, `+0xE8` and emits one effect through `0x80198FC0`.
///
/// # Safety
/// The effect manager `0x80429D60` must be valid.
///
/// # Confidence
/// medium - the flips and the effect id are literal; the two-element factor
/// table's role is inferred from the bit test.
pub unsafe fn fn_80b137a0(actor: usize) {
    let flags = platform::read_u32(actor + 4);
    let factor = read_f32(crate::platform::rel(DAT_80B32158) + (((flags >> 12) & 1) * 4) as usize);

    write_f32(actor + 0xF4, -read_f32(actor + 0xF4));
    write_f32(actor + 0xE8, -read_f32(actor + 0xE8) * factor);

    let amount = fn_80b13a10(actor) as i16 as i32 as u32;

    let mut position = crate::platform::GuestLocal::new( [0u8; 16]);
    call2(FN_8006A4B0, position.as_mut_ptr() as u32, (actor + 0xAC) as u32);
    call5(
        FN_80198FC0,
        platform::read_u32(DAT_80429D60),
        0x2D4,
        position.as_mut_ptr() as u32,
        amount,
        0,
    );
}

/// Selects the animation rate and the rotation speed from the current
/// animation and the spawn variant.
///
/// `+0x11C` takes one of five rates (table `0x80B32160`). For variant `0`
/// the `+0xF4` speed is only changed when the animation byte is non-zero; for
/// the other variants it comes from the per-variant/per-side table at
/// `0x80B320F8`, indexed by the `+0x348` side byte.
///
/// # Original
/// - Ghidra: `FUN_80b13840` at `0x80B13840` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b13840_FUN_80b13840.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `iron_ball` actor; flags at `+0x04`, side byte at `+0x348`.
///
/// # Side effects
/// Writes `+0x11C` and may write `+0xF4`.
///
/// # Safety
/// The `+0x1EC` animation object and the two tables must be readable.
///
/// # Confidence
/// medium - both indices and the two tables are literal; the table layout is
/// inferred from the byte offsets.
pub unsafe fn fn_80b13840(actor: usize) {
    let anim = call1(FN_80070760, (actor + 0x1EC) as u32) as u8;
    let variant = platform::read_u32(actor + 4) & 3;

    platform::write_u32(
        actor + 0x11C,
        platform::read_u32(crate::platform::rel(DAT_80B32160) + anim as usize * 4),
    );

    if variant == 0 {
        if anim != 0 {
            let index = call1(FN_800707E0, (actor + 0x1EC) as u32) as usize;
            platform::write_u32(
                actor + 0xF4,
                platform::read_u32(crate::platform::rel(DAT_80B32110) + index * 4),
            );
        }
    } else {
        let index = platform::read_u8(actor + 0x348) as usize * 4 + variant as usize * 8;
        platform::write_u32(
            actor + 0xF4,
            platform::read_u32(crate::platform::rel(DAT_80B320F8) + index),
        );
    }
}

/// Plays the `Wm_en_iron` effect through the `+0x55C` helper's `+0xA0` slot.
///
/// The position is the actor's position with `14.0` subtracted from y and
/// `5500.0` in z.
///
/// # Original
/// - Ghidra: `FUN_80b138e0` at `0x80B138E0` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b138e0_FUN_80b138e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `iron_ball` actor.
///
/// # Side effects
/// Runs one virtual method on the `+0x55C` helper.
///
/// # Safety
/// The helper's vtable must be valid.
///
/// # Confidence
/// medium - the slot, the name and the constants are literal; the slot's
/// exact effect semantics are inferred from the name.
pub unsafe fn fn_80b138e0(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        read_f32(actor + 0xAC),
        read_f32(actor + 0xB0) - read_f32(crate::platform::rel(DAT_80B32174)),
        read_f32(crate::platform::rel(DAT_80B32154)),
    ]);
    let holder = actor + 0x55C;
    let vtable = platform::read_u32(holder) as usize;
    call6(
        platform::read_u32(vtable + 0xA0) as usize,
        holder as u32,
        crate::platform::rel(STR_WM_EN_IRON_80B690B4) as u32,
        0,
        position.as_mut_ptr() as u32,
        0,
        0,
    );
}

/// Emits the landing smoke, choosing `Wm_en_sndlandsmk_s` for animation `0xC`
/// and `Wm_en_landsmoke_s` otherwise.
///
/// The position is the actor's position with `14.0` subtracted from y and
/// `5500.0` in z; the uniform scale is `1.5`.
///
/// # Original
/// - Ghidra: `FUN_80b13950` at `0x80B13950` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b13950_FUN_80b13950.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `iron_ball` actor.
///
/// # Side effects
/// Calls the shared effect spawner `0x8016C890` once.
///
/// # Safety
/// The `+0x1EC` animation object must be readable.
///
/// # Confidence
/// medium - both effect names, the position offsets and the scale are
/// literal; the animation-id comparison is taken verbatim from the export.
pub unsafe fn fn_80b13950(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        read_f32(actor + 0xAC),
        read_f32(actor + 0xB0) - read_f32(crate::platform::rel(DAT_80B32174)),
        read_f32(crate::platform::rel(DAT_80B32154)),
    ]);
    let scale = read_f32(crate::platform::rel(DAT_80B32178));
    let mut factors = crate::platform::GuestLocal::new( [scale; 3]);

    let name = if call1(FN_80070720, (actor + 0x1EC) as u32) as i16 == 0xC {
        crate::platform::rel(STR_WM_EN_SNDLANDSMK_S_80B690C0)
    } else {
        crate::platform::rel(STR_WM_EN_LANDSMOKE_S_80B690D4)
    };

    call5(
        FN_8016C890,
        name as u32,
        0,
        position.as_mut_ptr() as u32,
        0,
        factors.as_mut_ptr() as u32,
    );
}

/// Empty hook left in the state machine; the export contains only `return`.
///
/// # Original
/// - Ghidra: `FUN_80b13a00` at `0x80B13A00` (4 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b13a00_FUN_80b13a00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the body is literally empty.
pub unsafe fn fn_80b13a00() {}

/// Converts the larger of the two speed components into the effect amount.
///
/// # Original
/// - Ghidra: `FUN_80b13a10` at `0x80B13A10` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b13a10_FUN_80b13a10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `iron_ball` actor; speeds at `+0xE8` and `+0xEC`.
///
/// # Returns
/// `10.0 * max(|+0xE8|, |+0xEC|)`, truncated to an integer.
///
/// # Side effects
/// None.
///
/// # Safety
/// The actor must be readable.
///
/// # Confidence
/// high - the two absolute values, the maximum and the multiplier are literal.
pub unsafe fn fn_80b13a10(actor: usize) -> i32 {
    let mut largest = read_f32(actor + 0xEC).abs();
    let vertical = read_f32(actor + 0xE8).abs();
    if largest <= vertical {
        largest = vertical;
    }
    (read_f32(crate::platform::rel(DAT_80B3217C)) * largest) as i32
}

/// Advances the yaw word at `+0x104` by the speed-proportional step, in the
/// direction selected by the sign of `+0xE8`.
///
/// # Original
/// - Ghidra: `FUN_80b13a60` at `0x80B13A60` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b13a60_FUN_80b13a60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `iron_ball` actor; speed at `+0xE8`, yaw at `+0x104`.
///
/// # Side effects
/// Writes `+0x104`.
///
/// # Safety
/// The actor must be readable.
///
/// # Confidence
/// high - the truncation order, the two constants and both signs are literal.
pub unsafe fn fn_80b13a60(actor: usize) {
    let magnitude = read_f32(actor + 0xE8).abs();
    let step = (read_f32(crate::platform::rel(DAT_80B32184)) * magnitude * read_f32(crate::platform::rel(DAT_80B32180))) as i32 as i16;
    let yaw = platform::read_u16(actor + 0x104) as i16;
    let yaw = if read_f32(actor + 0xE8) < read_f32(crate::platform::rel(DAT_80B32120)) {
        yaw.wrapping_add(step)
    } else {
        yaw.wrapping_sub(step)
    };
    platform::write_u16(actor + 0x104, yaw as u16);
}

/// Deleting-destructor forwarder of the first `0x80B14000` actor; one of the
/// block's 48-byte thunks.
///
/// # Original
/// - Ghidra: `FUN_80b14680` at `0x80B14680` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b14680_FUN_80b14680.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` this-adjust operand is modelled by `interface_call`.
///
/// # Confidence
/// low - the visible call is exact, but the callee's role is not established.
pub unsafe fn fn_80b14680(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second copy of [`fn_80b14680`].
///
/// # Original
/// - Ghidra: `FUN_80b146b0` at `0x80B146B0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b146b0_FUN_80b146b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` this-adjust operand is modelled by `interface_call`.
///
/// # Confidence
/// low - byte-identical to the sibling, same unresolved callee role.
pub unsafe fn fn_80b146b0(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
