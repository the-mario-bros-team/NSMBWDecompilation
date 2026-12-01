//! `daEnTogeTekkyu_c`: 4 functions.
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
    if crate::game::layouts::DBaseActor::at(actor as usize).pos().x() - crate::game::layouts::DBaseActor::at(actor as usize).prev_pos().x() < zero {
        crate::game::layouts::DActor::at(actor as usize).set_facing(1);
    } else {
        crate::game::layouts::DActor::at(actor as usize).set_facing(0);
    }

    if call1(FN_80070CB0, (actor + 0x1EC) as u32) == 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).set_accel(zero);
    } else {
        if platform::read_u32(actor + 0x550) == 0 {
            fn_80b13950(actor);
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
            fn_80b138e0(actor);
        }

        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(zero);
        fn_80b13840(actor);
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
        fn_80b137a0(actor);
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
