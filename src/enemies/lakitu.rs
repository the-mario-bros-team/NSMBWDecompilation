//! `daEnJugem_c`: 11 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Recomputes the hover height `+0x6F8` from the player's level and clears
/// the rise phase.
///
/// The player is `0x80429E98 + index * 0x3B0` with index `0x8042A1C8 +
/// 0x120E`; a zero `+0x2C` clears the pointer. `0x8008E410` then resolves the
/// entry matching `+0x349`. When it returns `0` the carrier retires itself
/// through `0x80162510`. Otherwise the height is
/// `16.0 * (level + 10) - entry[+0x2] - entry[+0x6]` where `level` is bits
/// `20..23` of the actor flags at `+0x4`; `+0x724` records whether the
/// carrier is above `+0xB0`, and `+0xEC` becomes `+2.0` or `-2.0`.
///
/// # Original
/// - Ghidra: `FUN_80a92450` at `0x80A92450` (344 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a92450_FUN_80a92450.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - carrier object; `+0x349` selects the player entry.
///
/// # Side effects
/// Writes `+0x6F8`, `+0x724`, `+0xEC`, `+0x718` and the yaw through
/// [`fn_80a923b0`]; may retire the actor.
///
/// # Safety
/// The player table, the resolved entry and the actor must be valid.
///
/// # Confidence
/// medium - the arithmetic is explicit, but the two `u16` entry fields are
/// named only by their position in the player entry array.
pub unsafe fn fn_80a92450(actor: usize) {
    let player_index = platform::read_u8(platform::read_u32(DAT_8042A1C8) as usize + 0x120E) as usize;
    let mut player = platform::read_u32(DAT_80429E98) as usize + player_index * 0x3B0;
    if platform::read_u32(player + 0x2C) == 0 {
        player = 0;
    }

    let found = call3(
        FN_8008E410,
        player as u32,
        platform::read_u8(actor + 0x349) as u32,
        0,
    ) as usize;
    if found == 0 {
        call1(FN_80162510, actor as u32);
        return;
    }

    let level = (platform::read_u32(actor + 4) >> 20) & 0xF;
    let mut height = read_f32(crate::platform::rel(DAT_80B2EAE8)) * (level as f32 + 10.0);
    write_f32(actor + 0x6F8, height);

    height += -(platform::read_u16(found + 2) as f32) - (platform::read_u16(found + 6) as f32);
    write_f32(actor + 0x6F8, height);

    platform::write_u8(
        actor + 0x724,
        if height <= read_f32(actor + 0xB0) { 1 } else { 0 },
    );

    let mut pair = crate::platform::GuestLocal::new( [0u32; 2]);
    let mut second = crate::platform::GuestLocal::<u32>::new( 0u32);
    fn_80a92320(
        actor,
        pair.as_mut_ptr() as usize,
        ((second.as_mut_ptr() as *mut u32)) as usize,
    );
    fn_80a923b0(
        f32::from_bits(pair[0]) as f64,
        f32::from_bits(*second) as f64,
        actor,
    );

    if platform::read_u8(actor + 0x724) == 0 {
        platform::write_u32(actor + 0xEC, platform::read_u32(crate::platform::rel(DAT_80B2EAF0)));
    } else {
        platform::write_u32(actor + 0xEC, platform::read_u32(crate::platform::rel(DAT_80B2EAEC)));
    }
    platform::write_u32(actor + 0x718, 0);
}

/// Two-phase rise: fills `+0xDC` first, then follows the contact.
///
/// While `+0x718` is `0` the speed `+0xDC` rises by `0.1` up to `1.25`, is
/// copied to `+0xE0`/`+0xE4`, and the phase switches at the cap. Afterwards
/// the carrier integrates its position, aims at the contact and, when the
/// contact height `+0x6F8` crosses its own `+0xB0` in the direction recorded
/// at `+0x724`, snaps to that height and enters [`STATE_80B73FB8`].
///
/// # Original
/// - Ghidra: `FUN_80a925c0` at `0x80A925C0` (328 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a925c0_FUN_80a925c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - carrier object.
///
/// # Side effects
/// Advances the position and animation; may switch state.
///
/// # Safety
/// `actor`, the animation holder at `+0x548` and the contact actor must be
/// valid.
///
/// # Confidence
/// high - all branches and stores are explicit; the two untranslated
/// callees are kept by address.
pub unsafe fn fn_80a925c0(actor: usize) {
    let cap = read_f32(crate::platform::rel(DAT_80B2EA7C));
    if platform::read_u32(actor + 0x718) == 0 {
        let mut speed = read_f32(actor + 0xDC) + read_f32(crate::platform::rel(DAT_80B2EB00));
        write_f32(actor + 0xDC, speed);
        if cap <= speed {
            write_f32(actor + 0xDC, cap);
            platform::write_u32(actor + 0x718, 1);
        }
        write_f32(actor + 0xE0, read_f32(actor + 0xDC));
        write_f32(actor + 0xE4, read_f32(actor + 0xDC));
        return;
    }

    let mut first = crate::platform::GuestLocal::<u32>::new( 0u32);
    let mut second = crate::platform::GuestLocal::<u32>::new( 0u32);
    fn_80a92320(
        actor,
        ((first.as_mut_ptr() as *mut u32)) as usize,
        ((second.as_mut_ptr() as *mut u32)) as usize,
    );
    call1(FN_8006CD40, actor as u32);

    let delta = call0_ret_f64(crate::platform::rel(FN_80A91D70));
    write_f32(actor + 0xAC, (read_f32(actor + 0xAC) as f64 + delta) as f32);

    fn_80a923b0(
        f32::from_bits(*first) as f64,
        f32::from_bits(*second) as f64,
        actor,
    );

    let mut crossed = false;
    if platform::read_u8(actor + 0x724) == 0 {
        if read_f32(actor + 0x6F8) < read_f32(actor + 0xB0) {
            crossed = true;
        }
    } else if read_f32(actor + 0xB0) < read_f32(actor + 0x6F8) {
        crossed = true;
    }

    if crossed {
        platform::write_u32(actor + 0xEC, platform::read_u32(crate::platform::rel(DAT_80B2EAD0)));
        platform::write_u32(actor + 0xB0, platform::read_u32(actor + 0x6F8));
        switch_state(actor, crate::platform::rel(STATE_80B73FB8));
    }

    call1(crate::platform::rel(FN_80A91F40), actor as u32);
    let holder_vtable = platform::read_u32(actor + 0x548) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x548) as u32,
    );
}

/// Arms the dive: clears the dive counter and seeds the descent speeds.
///
/// The facing word `+0xF4` is `+2.0` when the carrier is left of the
/// reference mid-line (`+0x38 + +0x40 * 0.5`) and `-2.0` otherwise. The
/// vertical speed `+0xE8` is its negation, `+0x11C` becomes `0.0703125`,
/// `+0x700` becomes `(2048 + z) / 128` and `+0xB4` is set to `-2048`. A
/// matrix is then built from the actor and sound `0x1B8` is requested.
///
/// # Original
/// - Ghidra: `FUN_80a92710` at `0x80A92710` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a92710_FUN_80a92710.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - carrier object starting a dive.
///
/// # Side effects
/// Writes `+0x727`, `+0xF4`, `+0xE8`, `+0x11C`, `+0x700`, `+0xB4` and plays
/// sound `0x1B8` at the actor position.
///
/// # Safety
/// The reference object at `0x80429E00`, the sound manager at `0x80429D5C`
/// and the matrix scratch blocks must be valid.
///
/// # Confidence
/// high - every arithmetic step, the matrix helper and the sound id are
/// explicit.
pub unsafe fn fn_80a92710(actor: usize) {
    platform::write_u8(actor + 0x727, 0);

    let reference = platform::read_u32(DAT_80429E00) as usize;
    let mid_line =
        read_f32(reference + 0x38) + read_f32(reference + 0x40) * read_f32(crate::platform::rel(DAT_80B2EB04));
    if read_f32(actor + 0xAC) <= mid_line {
        platform::write_u32(actor + 0xF4, platform::read_u32(crate::platform::rel(DAT_80B2EAB0)));
    } else {
        platform::write_u32(actor + 0xF4, platform::read_u32(crate::platform::rel(DAT_80B2EAB4)));
    }

    let height_step =
        (read_f32(crate::platform::rel(DAT_80B2EB0C)) + read_f32(actor + 0xB4)) * read_f32(crate::platform::rel(DAT_80B2EB10));
    write_f32(actor + 0xE8, -read_f32(actor + 0xF4));
    platform::write_u32(actor + 0x11C, platform::read_u32(crate::platform::rel(DAT_80B2EB08)));
    write_f32(actor + 0x700, height_step);
    platform::write_u32(actor + 0xB4, platform::read_u32(crate::platform::rel(DAT_80B2EB14)));

    let mut matrix = crate::platform::GuestLocal::new( [0u32; 7]);
    call2(FN_8006CED0, matrix.as_mut_ptr() as u32, actor as u32);
    let mut point = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(FN_8006A4B0, point.as_mut_ptr() as u32, matrix.as_ptr() as u32);
    call4(
        FN_80197F00,
        platform::read_u32(DAT_80429D5C),
        0x1B8,
        point.as_ptr() as u32,
        0,
    );
}

/// Advances the dive until the third frame at the facing limit.
///
/// While the vertical speed `+0xE8` equals the facing word `+0xF4` the dive
/// counter `+0x727` grows to `3`, the facing is re-derived from the reference
/// mid-line and `+0x11C` decays toward `0.0234375`. The height `+0xB4` then
/// moves by `+0x700` and is clamped to `+0x6FC`; once the horizontal speed
/// passes `1.25` *and* the counter is `3` the height is clamped and
/// [`STATE_80B73FB8`] is entered. The speed triplet is finally set to
/// `+0xDC + 0.0078125`.
///
/// # Original
/// - Ghidra: `FUN_80a92800` at `0x80A92800` (420 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a92800_FUN_80a92800.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - carrier object in its dive step.
///
/// # Side effects
/// Writes the height, the facing, `+0x727`, `+0x11C`, the speed triplet and
/// the animation; may switch state.
///
/// # Safety
/// `actor` and the reference object must be valid.
///
/// # Confidence
/// high - the flow matches the export; the export's `GQR0`/`ldexpf` lines
/// are compiler paired-single artefacts, not code, and are omitted.
pub unsafe fn fn_80a92800(actor: usize) {
    let mut first = crate::platform::GuestLocal::<u32>::new( 0u32);
    let mut second = crate::platform::GuestLocal::<u32>::new( 0u32);
    fn_80a92320(
        actor,
        ((first.as_mut_ptr() as *mut u32)) as usize,
        ((second.as_mut_ptr() as *mut u32)) as usize,
    );
    call1(FN_8006CD90, actor as u32);
    call1(FN_8006CD40, actor as u32);

    let delta = call0_ret_f64(crate::platform::rel(FN_80A91D70));
    write_f32(actor + 0xAC, (read_f32(actor + 0xAC) as f64 + delta) as f32);

    if read_f32(actor + 0xE8) == read_f32(actor + 0xF4) {
        let frame = platform::read_u8(actor + 0x727);
        if frame < 3 {
            platform::write_u8(actor + 0x727, frame + 1);
        }

        let reference = platform::read_u32(DAT_80429E00) as usize;
        let mid_line =
            read_f32(reference + 0x38) + read_f32(reference + 0x40) * read_f32(crate::platform::rel(DAT_80B2EB04));
        if read_f32(actor + 0xAC) <= mid_line {
            platform::write_u32(actor + 0xF4, platform::read_u32(crate::platform::rel(DAT_80B2EAB0)));
        } else {
            platform::write_u32(actor + 0xF4, platform::read_u32(crate::platform::rel(DAT_80B2EAB4)));
        }

        let floor = read_f32(crate::platform::rel(DAT_80B2EB18));
        let mut step = read_f32(actor + 0x11C) - floor;
        write_f32(actor + 0x11C, step);
        if step < floor {
            write_f32(actor + 0x11C, floor);
        }
    }

    fn_80a923b0(
        f32::from_bits(*first) as f64,
        f32::from_bits(*second) as f64,
        actor,
    );

    let per_frame = read_f32(crate::platform::rel(DAT_80B2EB10));
    let mut height = read_f32(actor + 0xB4) + read_f32(actor + 0x700);
    write_f32(actor + 0xB4, height);
    let mut speed = (read_f32(actor + 0xDC) + per_frame) as f64;

    if read_f32(actor + 0x6FC) <= height {
        write_f32(actor + 0xB4, read_f32(actor + 0x6FC));
    }

    let cap = read_f32(crate::platform::rel(DAT_80B2EA7C)) as f64;
    if cap < speed {
        speed = cap;
        if platform::read_u8(actor + 0x727) == 3 {
            write_f32(actor + 0xB4, read_f32(actor + 0x6FC));
            switch_state(actor, crate::platform::rel(STATE_80B73FB8));
            speed = cap;
        }
    }

    call1(crate::platform::rel(FN_80A91F40), actor as u32);
    write_f32(actor + 0xDC, speed as f32);
    write_f32(actor + 0xE0, speed as f32);
    write_f32(actor + 0xE4, speed as f32);

    let holder_vtable = platform::read_u32(actor + 0x548) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x548) as u32,
    );
}

/// Wait entry: caches the contact variant and resets the dive acceleration.
///
/// The contact is queried through [`fn_80a92320`]; when one exists its class
/// name byte (vtable `+0x6C`) is stored in the transform holder at `+0x1EC`,
/// the facing word is chosen by [`fn_80a921f0`] and `+0x11C` is reset to
/// `0.0234375`.
///
/// # Original
/// - Ghidra: `FUN_80a929b0` at `0x80A929B0` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a929b0_FUN_80a929b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - carrier object entering its wait step.
///
/// # Side effects
/// Fills the transform holder `+0x1EC` and writes `+0x11C` and `+0xF4`.
///
/// # Safety
/// The contact actor and its vtable must be valid when one is returned.
///
/// # Confidence
/// high - the query, the name accessor and both stores are explicit.
pub unsafe fn fn_80a929b0(actor: usize) {
    let mut first = crate::platform::GuestLocal::<u32>::new( 0u32);
    let mut second = crate::platform::GuestLocal::<u32>::new( 0u32);
    let contact = fn_80a92320(
        actor,
        ((first.as_mut_ptr() as *mut u32)) as usize,
        ((second.as_mut_ptr() as *mut u32)) as usize,
    );
    if contact == 0 {
        return;
    }

    let contact_vtable = platform::read_u32(contact + 0x60) as usize;
    let name = call1(
        platform::read_u32(contact_vtable + 0x6C) as usize,
        contact as u32,
    ) as usize;
    let variant = platform::read_u8(name) as i8;

    call5(
        FN_8006D090,
        (actor + 0x1EC) as u32,
        actor as u32,
        crate::platform::rel(DAT_80B2EAA4) as u32,
        0,
        0,
    );
    fn_80a921f0(actor, variant as i32);
    platform::write_u32(actor + 0x11C, platform::read_u32(crate::platform::rel(DAT_80B2EB18)));
}

/// Contact-follow step: keeps the aim, then arms one of two attack states.
///
/// The contact variant is re-read each frame. The position is integrated,
/// the aim is refreshed when `+0xE8 == +0xF4`, and the attack descriptor
/// [`STATE_80B73FF8`] is entered when `+0x704 == 1` and the short at `+0x438`
/// is non-zero, or when bit 4 of the flags at `+0x4` is set and `+0x438` is
/// non-zero. The other case runs the drop handler and the animation instead.
///
/// # Original
/// - Ghidra: `FUN_80a92a50` at `0x80A92A50` (316 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a92a50_FUN_80a92a50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - carrier object in its follow step.
///
/// # Side effects
/// Advances position, aim, holder `+0x1EC` and animation; may switch state.
///
/// # Safety
/// The contact actor, `0x80A91D70` and `0x80A91F40` must be valid.
///
/// # Confidence
/// high - the three-way attack branch and every store are explicit.
pub unsafe fn fn_80a92a50(actor: usize) {
    let mut first = crate::platform::GuestLocal::<u32>::new( 0u32);
    let mut second = crate::platform::GuestLocal::<u32>::new( 0u32);
    let contact = fn_80a92320(
        actor,
        ((first.as_mut_ptr() as *mut u32)) as usize,
        ((second.as_mut_ptr() as *mut u32)) as usize,
    );
    if contact == 0 {
        return;
    }

    let contact_vtable = platform::read_u32(contact + 0x60) as usize;
    let name = call1(
        platform::read_u32(contact_vtable + 0x6C) as usize,
        contact as u32,
    ) as usize;
    let variant = platform::read_u8(name) as i8 as i32;

    call1(FN_8006CD90, actor as u32);
    call1(FN_8006CD40, actor as u32);
    let delta = call0_ret_f64(crate::platform::rel(FN_80A91D70));
    write_f32(actor + 0xAC, (read_f32(actor + 0xAC) as f64 + delta) as f32);
    call1(FN_8006DB30, (actor + 0x1EC) as u32);

    if read_f32(actor + 0xE8) == read_f32(actor + 0xF4) {
        fn_80a921f0(actor, variant);
    }

    fn_80a923b0(
        f32::from_bits(*first) as f64,
        f32::from_bits(*second) as f64,
        actor,
    );

    if platform::read_i32(actor + 0x704) == 1 && platform::read_u16(actor + 0x438) as i16 != 0 {
        switch_state(actor, crate::platform::rel(STATE_80B73FF8));
    } else if ((platform::read_u32(actor + 4) >> 4) & 1) == 0
        || platform::read_u16(actor + 0x438) as i16 == 0
    {
        call1(crate::platform::rel(FN_80A91F40), actor as u32);
        let holder_vtable = platform::read_u32(actor + 0x548) as usize;
        call1(
            platform::read_u32(holder_vtable + 0x1C) as usize,
            (actor + 0x548) as u32,
        );
    } else {
        switch_state(actor, crate::platform::rel(STATE_80B73FF8));
    }
}

/// Contact-follow step without the attack branch.
///
/// Same prologue as [`fn_80a92a50`] (contact query, name accessor, position
/// integration, aim refresh, field refresh, drop handler, animation), but
/// the aim is never re-derived and no state is entered. The accessor result
/// is discarded, exactly as in the export.
///
/// # Original
/// - Ghidra: `FUN_80a92bc0` at `0x80A92BC0` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a92bc0_FUN_80a92bc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - carrier object in its follow step.
///
/// # Side effects
/// Advances position, holder `+0x1EC` and animation.
///
/// # Safety
/// The contact actor, `0x80A91D70` and `0x80A91F40` must be valid.
///
/// # Confidence
/// high - the body is a strict subset of [`fn_80a92a50`].
pub unsafe fn fn_80a92bc0(actor: usize) {
    let mut first = crate::platform::GuestLocal::<u32>::new( 0u32);
    let mut second = crate::platform::GuestLocal::<u32>::new( 0u32);
    let contact = fn_80a92320(
        actor,
        ((first.as_mut_ptr() as *mut u32)) as usize,
        ((second.as_mut_ptr() as *mut u32)) as usize,
    );
    if contact == 0 {
        return;
    }

    let contact_vtable = platform::read_u32(contact + 0x60) as usize;
    call1(
        platform::read_u32(contact_vtable + 0x6C) as usize,
        contact as u32,
    );

    call1(FN_8006CD90, actor as u32);
    call1(FN_8006CD40, actor as u32);
    let delta = call0_ret_f64(crate::platform::rel(FN_80A91D70));
    write_f32(actor + 0xAC, (read_f32(actor + 0xAC) as f64 + delta) as f32);
    call1(FN_8006DB30, (actor + 0x1EC) as u32);

    fn_80a923b0(
        f32::from_bits(*first) as f64,
        f32::from_bits(*second) as f64,
        actor,
    );

    call1(crate::platform::rel(FN_80A91F40), actor as u32);
    let holder_vtable = platform::read_u32(actor + 0x548) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x548) as u32,
    );
}

/// Descent step: damps the speeds, drifts vertically, then retires.
///
/// [`fn_80a922c0`] first decrements `+0x708`; while it reports `0` the speed
/// `+0xDC` rises by `0.015625` to `1.25`, both `+0xE8`/`+0xEC` are blended to
/// zero with rate `0.0625`, and while `+0xEC` is zero and `+0x710` is set the
/// height `+0xB0` drifts by `0.075` in the direction selected by the event
/// object `+0x38`. The aim `+0x102` is levelled through `0x8015F4F0`
/// (`mode 0xC0`) or the `+0x720` timer is decremented. When the countdown has
/// expired the actor is retired through `0x80064D10`.
///
/// # Original
/// - Ghidra: `FUN_80a92ca0` at `0x80A92CA0` (360 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a92ca0_FUN_80a92ca0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - carrier object in its descent step.
///
/// # Side effects
/// Writes `+0xDC`/`+0xE0`/`+0xE4`, `+0xE8`, `+0xEC`, `+0xB0`, `+0x720` and
/// `+0x102`; may retire the actor.
///
/// # Safety
/// The event object at `0x80429D40` and the animation holder must be valid.
///
/// # Confidence
/// medium - every branch is explicit; `0x80A922C0` is printed without its
/// argument, which is forwarded here from `actor`.
pub unsafe fn fn_80a92ca0(actor: usize) {
    if fn_80a922c0(actor) != 0 {
        call2(FN_80064D10, actor as u32, 0);
        return;
    }

    let cap = read_f32(crate::platform::rel(DAT_80B2EA7C));
    if read_f32(actor + 0xDC) < cap {
        let mut speed = read_f32(actor + 0xDC) + read_f32(crate::platform::rel(DAT_80B2EB1C));
        if cap < speed {
            speed = cap;
        }
        write_f32(actor + 0xDC, speed);
        write_f32(actor + 0xE0, speed);
        write_f32(actor + 0xE4, speed);
    }

    let zero = read_f32(crate::platform::rel(DAT_80B2EAD0)) as f64;
    if zero != read_f32(actor + 0xE8) as f64 {
        call3_f64_f64(
            FN_8015F470,
            zero,
            read_f32(crate::platform::rel(DAT_80B2EB20)) as f64,
            (actor + 0xE8) as u32,
        );
    }
    if zero != read_f32(actor + 0xEC) as f64 {
        call3_f64_f64(
            FN_8015F470,
            zero,
            read_f32(crate::platform::rel(DAT_80B2EB20)) as f64,
            (actor + 0xEC) as u32,
        );
    }

    call1(FN_8006CD40, actor as u32);

    if read_f32(crate::platform::rel(DAT_80B2EAD0)) == read_f32(actor + 0xEC)
        && platform::read_u32(actor + 0x710) != 0
    {
        let event = platform::read_u32(DAT_80429D40) as usize;
        let drift = read_f32(crate::platform::rel(DAT_80B2EB24));
        if platform::read_i32(event + 0x38) == 0 {
            write_f32(actor + 0xB0, read_f32(actor + 0xB0) + drift);
        } else {
            write_f32(actor + 0xB0, read_f32(actor + 0xB0) - drift);
        }
    }

    if platform::read_u16(actor + 0x720) == 0 {
        let mut angle = crate::platform::GuestLocal::new( platform::read_u16(actor + 0x102) as i16);
        call3(FN_8015F4F0, ((angle.as_mut_ptr() as *mut i16)) as u32, 0, 0xC0);
        platform::write_u16(actor + 0x102, *angle as u16);
    } else {
        let timer = platform::read_u16(actor + 0x720) as i16;
        platform::write_u16(actor + 0x720, timer.wrapping_sub(1) as u16);
    }

    let holder_vtable = platform::read_u32(actor + 0x548) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x548) as u32,
    );
}

/// Attaches the carrier to a player: copies position, angles and variant.
///
/// The player comes from `0x8005F900` or, when `+0x70C` is non-zero, from
/// `0x8005FA60`, indexed by the signed byte `+0x726`. Its position is copied
/// to `+0xAC..+0xB4`, its `+0x100/+0x102/+0x104` angles to the same offsets,
/// and its `+0x348` byte is copied. `+0xEC` becomes `-1.5` and `+0x710` is
/// set to `1`.
///
/// # Original
/// - Ghidra: `FUN_80a92e10` at `0x80A92E10` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a92e10_FUN_80a92e10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - carrier object being attached.
///
/// # Side effects
/// Copies nine words from the player and writes `+0xEC`/`+0x710`.
///
/// # Safety
/// The player lookup must return a live object; the export has no null test
/// before the copy.
///
/// # Confidence
/// high - the selector, the transform copy and both stores are explicit.
pub unsafe fn fn_80a92e10(actor: usize) {
    let index = platform::read_u8(actor + 0x726) as i8 as i32;
    let player = if platform::read_u32(actor + 0x70C) == 0 {
        call1(FN_8005F900, index as u32) as usize
    } else {
        call1(FN_8005FA60, index as u32) as usize
    };

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    call2(
        FN_8004A7B0,
        position.as_mut_ptr() as u32,
        player as u32,
    );
    platform::write_u32(actor + 0xAC, position[0]);
    platform::write_u32(actor + 0xB0, position[1]);
    platform::write_u32(actor + 0xB4, position[2]);

    platform::write_u16(actor + 0x100, platform::read_u16(player + 0x100));
    platform::write_u16(actor + 0x102, platform::read_u16(player + 0x102));
    platform::write_u16(actor + 0x104, platform::read_u16(player + 0x104));
    platform::write_u8(actor + 0x348, platform::read_u8(player + 0x348));

    platform::write_u32(actor + 0xEC, platform::read_u32(crate::platform::rel(DAT_80B2EB28)));
    platform::write_u32(actor + 0x710, 1);
}

/// Detaches the carrier from its player and clears the index byte.
///
/// The same player lookup as [`fn_80a92e10`] runs; when a player is found it
/// is released through `0x8004A790`. The `+0x726` index is then set to
/// `0xFF`.
///
/// # Original
/// - Ghidra: `FUN_80a92ed0` at `0x80A92ED0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a92ed0_FUN_80a92ed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - carrier object being released.
///
/// # Side effects
/// Calls the player cleanup and writes `+0x726`.
///
/// # Safety
/// The player lookup may return `0`, which is tested.
///
/// # Confidence
/// high - the lookup, the guarded call and the sentinel store are explicit.
pub unsafe fn fn_80a92ed0(actor: usize) {
    let index = platform::read_u8(actor + 0x726) as i8 as i32;
    let player = if platform::read_u32(actor + 0x70C) == 0 {
        call1(FN_8005F900, index as u32) as usize
    } else {
        call1(FN_8005FA60, index as u32) as usize
    };

    if player != 0 {
        call1(FN_8004A790, player as u32);
    }
    platform::write_u8(actor + 0x726, 0xFF);
}

/// Steps the player-anchored chaser one frame: resolve the linked player, run
/// the scale ramp, snap to the player's contact bits, pick the facing quartet,
/// steer toward it and clamp the position into the stage/player region.
///
/// The body is the module's standard chaser skeleton. It resolves the player
/// either directly (`0x8005F900`) or through the "attached" registry
/// (`0x8005FA60`, selected by `+0x70C`), bails out with the `0x80B74038` clip
/// when the player is gone or replaced, and otherwise:
///
/// * ramps `+0xDC`/`+0xE0`/`+0xE4` by `1/64` per frame up to `1.25` while below
///   `1.0`;
/// * on a `0x80070CB0` ceiling hit with a negative `+0xEC`, zeroes the vertical
///   speed and either masks the low four bits of the player's y (`(y as i32) &
///   !0xF`, the `fctiwz` + `0x43300000` idiom) or copies the player position's
///   y;
/// * snaps x on player flag `0x60`, y on flag `0x02`;
/// * selects the `+0x114`/`+0x118`/`+0x11C`/`+0xF4` facing quartet from the
///   player's `+0xEA8` sub-state and the four `+0xEA4` predicates;
/// * steps `+0x102` toward the `0x80B2EB2C`/`0x80B2EB30` table value with a
///   `0x200`, `0x400` or `0x800` bound;
/// * clamps x into `[0x80429E00 +0x38, +0x40]` and then to
///   `0x80429D40 +0x44`, and y to `-(0x80429DD0 + 0x90038) - 16.0`;
/// * ends with vtable slot `+0x1C` of the `+0x548` child.
///
/// # Original
/// - Ghidra: `FUN_80a92f40` at `0x80A92F40` (1172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a92f40_FUN_80a92f40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the chaser; `+0x60` vtable, `+0xAC/B0/B4` position,
///   `+0xDC/E0/E4` scale, `+0xE8/EC` velocity pair, `+0xF4` turn step,
///   `+0x102` angle, `+0x114/118/11C` facing quartet, `+0x348` facing byte,
///   `+0x548` child object, `+0x70C` "attached" word and `+0x726` player index.
///
/// # Side effects
/// Writes the scale, velocity, facing quartet, angle and position fields, and
/// calls the animation/player helpers and the `+0x548` child's step.
///
/// # Safety
/// `this` and the resolved player must be live; the player manager pointers at
/// `0x80429E00`, `0x80429D40` and `0x80429DD0` must be initialised.
///
/// # Confidence
/// medium - all 293 instructions decode and every constant/offset is literal
/// (the export's `int` fields are the `f32` fields noted above); the four
/// `0x8005E4F0..0x8005E520` predicates and `0x80A922C0` are `main.dol`/module
/// helpers whose contracts are read from this body's use only.
pub unsafe fn fn_80a92f40(this: usize) {
    // observed: `lwz r0,0x70C(r3)` / `cmpwi` / `bne` then `lbz r3,0x726` /
    // `extsb r3,r3` / `bl 0x8005F900` or `bl 0x8005FA60`.
    let player_index = (crate::game::layouts::DaEnJugem::at(this as usize).unk_726() as i8 as i32) as u32;
    let player = if crate::game::layouts::DaEnJugem::at(this as usize).unk_70c() == 0 {
        call1(FN_8005F900, player_index)
    } else {
        call1(FN_8005FA60, player_index)
    } as usize;

    if player == 0 {
        // observed: `lwz r12,0x60(r29)` / `lwz r12,0xD4(r12)` / `bctrl` with
        // r3 = this, r4 = 0x80B74038.
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        let clip = platform::read_u32(vtable + 0xD4) as usize;
        let _ = call2(clip, this as u32, crate::platform::rel(W156_STR_80B74038) as u32);
        return;
    }

    // observed: `bl 0x80A922C0` / `cmpwi r3,0` / `beq` continue, else
    // `bl 0x80064D10(this,0)` and return.
    if call1(crate::platform::rel(W156_FN_80A922C0), this as u32) != 0 {
        let _ = call2(FN_80064D10, this as u32, 0);
        return;
    }

    // observed: `lwz r3,0x1008(r30)` / `lwz r0,0(r29)` / `cmp` / `beq`.
    if platform::read_u32(player + 0x1008) != platform::read_u32(this) {
        let _ = call1(crate::platform::rel(W156_FN_80A91D10), this as u32);
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        let clip = platform::read_u32(vtable + 0xD4) as usize;
        let _ = call2(clip, this as u32, crate::platform::rel(W156_STR_80B74038) as u32);
        return;
    }

    // observed: `lfs f2,0xDC` / `lfs f0,0x98(r31)` = 1.0 / `fcmpo` / `bge`;
    // inside, `fadds` with 0.015625, `fcmpo` against 1.25 and a conditional
    // `fmr` clamp, then three `stfs`.
    if crate::game::layouts::DBaseActor::at(this as usize).scale().x() < read_f32(crate::platform::rel(W156_F32_80B2EAE0)) {
        let mut scale = crate::game::layouts::DBaseActor::at(this as usize).scale().x() + read_f32(crate::platform::rel(W156_F32_80B2EB1C));
        if scale > read_f32(crate::platform::rel(W156_F32_80B2EA7C)) {
            scale = read_f32(crate::platform::rel(W156_F32_80B2EA7C));
        }
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(scale);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(scale);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(scale);
    }

    // observed: `bl 0x80070CB0` / `cmpwi` / `beq`; then `lfs f1,0xEC` /
    // `fcmpo f1,0.0` / `bge`.
    if call1(FN_80070CB0, (player + 0x1EC) as u32) != 0
        && crate::game::layouts::DBaseActor::at(this as usize).speed().y() < read_f32(crate::platform::rel(W156_F32_80B2EAD0))
    {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W156_F32_80B2EAD0)));
        // observed: `bl 0x80070720` / `rlwinm r0,r3,0,16,31` / `cmpli 3`.
        if (call1(FN_80070720, (player + 0x1EC) as u32) as u16) == 3 {
            // observed: `lfs f0,0xB0(r30)` / `fctiwz` / `rlwinm r0,r0,0,0,27`
            // / `xoris 0x8000` / `lfd` / `fsubs` / `stfs f0,0xB0(r29)`.
            let truncated = read_f32(player + 0xB0) as i32 & !0xF;
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(truncated as f32);
        } else {
            // observed: `addi r3,r1,0x2C` / `mr r4,r30` / `bl 0x8004A7B0` /
            // `lfs f0,0x30(r1)` / `stfs f0,0xB0(r29)`.
            let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
            let _ = call2(FN_8004A7B0, position.as_mut_ptr() as u32, player as u32);
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(f32::from_bits(position[1]));
        }
    }

    // observed: `lwz r0,0x10D4(r30)` / `rlwinm r0,r0,0,25,26` / `beq`;
    // `stfs 0.0,0xE8` then `0x8004A7B0(&v,p)` and `v[0] -> +0xAC`.
    let contact = platform::read_u32(player + 0x10D4);
    if contact & 0x60 != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(crate::platform::rel(W156_F32_80B2EAD0)));
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        let _ = call2(FN_8004A7B0, position.as_mut_ptr() as u32, player as u32);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(f32::from_bits(position[0]));
    }
    // observed: a fresh `lwz 0x10D4` / `rlwinm 0,30,30` / `beq`; `stfs 0.0,0xEC`
    // and `v[1] -> +0xB0`.
    let contact_y = platform::read_u32(player + 0x10D4);
    if contact_y & 0x02 != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W156_F32_80B2EAD0)));
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        let _ = call2(FN_8004A7B0, position.as_mut_ptr() as u32, player as u32);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(f32::from_bits(position[1]));
    }

    // observed: `lhz r0,0xEA8(r30)` / `cmpwi` / `beq` to the neutral quartet.
    if platform::read_u16(player + 0xEA8) == 0 {
        crate::game::layouts::DBaseActor::at(this as usize).set_accel(read_f32(crate::platform::rel(W156_F32_80B2EB20)));
        crate::game::layouts::DBaseActor::at(this as usize).set_gravity(read_f32(crate::platform::rel(W156_F32_80B2EB40)));
        crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(read_f32(crate::platform::rel(W156_F32_80B2EAD0)));
        crate::game::layouts::DBaseActor::at(this as usize).set_fall_speed_limit(read_f32(crate::platform::rel(W156_F32_80B2EB44)));
    } else {
        // observed: `bl 0x8005E4F0` -> -0.125 / 1.625; else `bl 0x8005E500`
        // -> -0.125 / -2.375; else -0.0625 / -0.375.
        if call1(W156_FN_8005E4F0, (player + 0xEA4) as u32) != 0 {
            crate::game::layouts::DBaseActor::at(this as usize).set_gravity(read_f32(crate::platform::rel(W156_F32_80B2EB34)));
            crate::game::layouts::DBaseActor::at(this as usize).set_fall_speed_limit(read_f32(crate::platform::rel(W156_F32_80B2EB38)));
        } else if call1(W156_FN_8005E500, (player + 0xEA4) as u32) != 0 {
            crate::game::layouts::DBaseActor::at(this as usize).set_gravity(read_f32(crate::platform::rel(W156_F32_80B2EB34)));
            crate::game::layouts::DBaseActor::at(this as usize).set_fall_speed_limit(read_f32(crate::platform::rel(W156_F32_80B2EB3C)));
        } else {
            crate::game::layouts::DBaseActor::at(this as usize).set_gravity(read_f32(crate::platform::rel(W156_F32_80B2EB40)));
            crate::game::layouts::DBaseActor::at(this as usize).set_fall_speed_limit(read_f32(crate::platform::rel(W156_F32_80B2EB44)));
        }
        // observed: `bl 0x8005E510` -> `+0x348 = 1`, 0.125 / -2.0; else
        // `bl 0x8005E520` -> `+0x348 = 0`, 0.125 / 2.0; else 0.0625 / 0.0.
        if call1(W156_FN_8005E510, (player + 0xEA4) as u32) != 0 {
            crate::game::layouts::DActor::at(this as usize).set_facing(1);
            crate::game::layouts::DBaseActor::at(this as usize).set_accel(read_f32(crate::platform::rel(W156_F32_80B2EB48)));
            crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(read_f32(crate::platform::rel(W156_F32_80B2EAEC)));
        } else if call1(W156_FN_8005E520, (player + 0xEA4) as u32) != 0 {
            crate::game::layouts::DActor::at(this as usize).set_facing(0);
            crate::game::layouts::DBaseActor::at(this as usize).set_accel(read_f32(crate::platform::rel(W156_F32_80B2EB48)));
            crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(read_f32(crate::platform::rel(W156_F32_80B2EAF0)));
        } else {
            crate::game::layouts::DBaseActor::at(this as usize).set_accel(read_f32(crate::platform::rel(W156_F32_80B2EB20)));
            crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(read_f32(crate::platform::rel(W156_F32_80B2EAD0)));
        }
    }

    // observed: `lwz r0,0x70C` / `cmpwi` / `bne`; the free arm indexes
    // 0x80B2EB2C by `+0x348` and passes 0x200, the attached arm indexes
    // 0x80B2EB30 by `+0x348` (or the player's `+0x1540`) and passes 0x400/0x800.
    if crate::game::layouts::DaEnJugem::at(this as usize).unk_70c() == 0 {
        let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
        let target = platform::read_u16(crate::platform::rel(W156_TABLE_80B2EB2C) + side * 2) as i16;
        let _ = call3(FN_8015F340, (this + 0x102) as u32, target as i32 as u32, 0x200);
    } else {
        let mut side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
        let mut limit = 0x400;
        if call2(FN_80056CF0, player as u32, 0xB0) != 0 {
            side = platform::read_u8(player + 0x1540) as usize;
            limit = 0x800;
        }
        let target = platform::read_u16(crate::platform::rel(W156_TABLE_80B2EB30) + side * 2) as i16;
        let _ = call3(FN_8015F340, (this + 0x102) as u32, target as i32 as u32, limit);
    }

    let _ = call1(FN_8006CD90, this as u32);
    let _ = call1(FN_8006CE70, this as u32);
    let _ = call1(FN_8006CD40, this as u32);

    // observed: `lwz r3,-0x6200(r3=0x80430000)` = 0x80429E00 / `lfs f2,0x38(r3)`
    // / `fcmpo f2,x` / `ble` to the upper-bound arm.
    let region = platform::read_u32(W155_PTR_80429E00) as usize;
    let lower = read_f32(region + 0x38);
    if lower > crate::game::layouts::DBaseActor::at(this as usize).pos().x() {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(lower);
        if crate::game::layouts::DBaseActor::at(this as usize).speed().x() < read_f32(crate::platform::rel(W156_F32_80B2EAD0)) {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(crate::platform::rel(W156_F32_80B2EAD0)));
        }
    } else {
        // observed: `lfs f1,0x40(r3)` / `fadds f2,f2,f1` / `fcmpo f2,x` / `bge`.
        let upper = lower + read_f32(region + 0x40);
        if upper < crate::game::layouts::DBaseActor::at(this as usize).pos().x() {
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(upper);
            if crate::game::layouts::DBaseActor::at(this as usize).speed().x() > read_f32(crate::platform::rel(W156_F32_80B2EAD0)) {
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(crate::platform::rel(W156_F32_80B2EAD0)));
            }
        }
    }

    // observed: `lwz r3,0x10D4` / `rlwinm 0,12,12` / `bne` then
    // `rlwinm 0,11,11` / `beq` - i.e. the 0x80000 or 0x100000 flag.
    let pushed = platform::read_u32(player + 0x10D4);
    if pushed & 0x0018_0000 != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(crate::platform::rel(W156_F32_80B2EAD0)));
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        let _ = call2(FN_8004A7B0, position.as_mut_ptr() as u32, player as u32);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(f32::from_bits(position[0]));
    }

    // observed: `lwz r3,-0x62C0(r3)` = 0x80429D40 / `lfs f2,0x44(r3)` /
    // `fcmpo f2,0.0` / `ble`; `fcmpo x,f2` / `ble`.
    let limit = read_f32(platform::read_u32(W156_PTR_80429D40) as usize + 0x44);
    if read_f32(crate::platform::rel(W156_F32_80B2EAD0)) < limit && limit < crate::game::layouts::DBaseActor::at(this as usize).pos().x() {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(limit);
        if crate::game::layouts::DBaseActor::at(this as usize).speed().x() > read_f32(crate::platform::rel(W156_F32_80B2EAD0)) {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(crate::platform::rel(W156_F32_80B2EAD0)));
        }
    }

    // observed: `lfs f2,0xA0(r31)` = 16.0 / `lfs f1,0x3C(r3)` / `fadds` /
    // `fneg f1,f1` / `fcmpo` / `bge`; then the 0x80429DD0 `+0x90038` floor.
    let ceiling = read_f32(region + 0x3C);
    if -ceiling < read_f32(crate::platform::rel(W156_F32_80B2EAE8)) + crate::game::layouts::DBaseActor::at(this as usize).pos().y() {
        let rising = crate::game::layouts::DBaseActor::at(this as usize).speed().y() > read_f32(crate::platform::rel(W156_F32_80B2EAD0));
        let floor = read_f32(platform::read_u32(W155_PTR_80429DD0) as usize + 0x90038);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(-floor - read_f32(crate::platform::rel(W156_F32_80B2EAE8)));
        if rising {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W156_F32_80B2EAD0)));
        }
    }

    // observed: `lwz r12,0x548(r29)` / `addi r3,r29,0x548` /
    // `lwz r12,0x1C(r12)` / `bctrl`.
    let child = crate::game::layouts::DaEnJugem::at(this as usize).unk_548() as usize;
    let step = platform::read_u32(child + 0x1C) as usize;
    let _ = call1(step, (this + 0x548) as u32);
}
