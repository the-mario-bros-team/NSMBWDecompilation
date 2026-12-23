//! `daEnJugem_c`: 31 functions.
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
        crate::game::layouts::DActor::at(actor as usize).unk_349() as u32,
        0,
    ) as usize;
    if found == 0 {
        call1(FN_80162510, actor as u32);
        return;
    }

    let level = (platform::read_u32(actor + 4) >> 20) & 0xF;
    let mut height = read_f32(crate::platform::rel(DAT_80B2EAE8)) * (level as f32 + 10.0);
    crate::game::layouts::DaEnJugem::at(actor as usize).set_unk_6f8(height);

    height += -(platform::read_u16(found + 2) as f32) - (platform::read_u16(found + 6) as f32);
    crate::game::layouts::DaEnJugem::at(actor as usize).set_unk_6f8(height);

    crate::game::layouts::DaEnJugem::at(actor as usize).set_unk_724(if crate::game::layouts::DBaseActor::at(actor as usize).pos().y() < height { 0 } else { 1 });

    let mut pair = crate::platform::GuestLocal::new( [0u32; 2]);
    let mut second = crate::platform::GuestLocal::<u32>::new( 0u32);
    platform::in_frame(crate::platform::rel(0x80A9_2320u32), || fn_80a92320(
        actor,
        pair.as_mut_ptr() as usize,
        ((second.as_mut_ptr() as *mut u32)) as usize,
    ));
    platform::in_frame(crate::platform::rel(0x80A9_23B0u32), || fn_80a923b0(
        f32::from_bits(pair[0]) as f64,
        f32::from_bits(*second) as f64,
        actor,
    ));

    if crate::game::layouts::DaEnJugem::at(actor as usize).unk_724() == 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2EAF0))));
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2EAEC))));
    }
    crate::game::layouts::DaEnJugem::at(actor as usize).set_unk_718(0);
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
    if crate::game::layouts::DaEnJugem::at(actor as usize).unk_718() == 0 {
        let mut speed = crate::game::layouts::DBaseActor::at(actor as usize).scale().x() + read_f32(crate::platform::rel(DAT_80B2EB00));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(speed);
        if cap <= speed {
            crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(cap);
            crate::game::layouts::DaEnJugem::at(actor as usize).set_unk_718(1);
        }
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(crate::game::layouts::DBaseActor::at(actor as usize).scale().x());
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(crate::game::layouts::DBaseActor::at(actor as usize).scale().x());
        return;
    }

    let mut first = crate::platform::GuestLocal::<u32>::new( 0u32);
    let mut second = crate::platform::GuestLocal::<u32>::new( 0u32);
    platform::in_frame(crate::platform::rel(0x80A9_2320u32), || fn_80a92320(
        actor,
        ((first.as_mut_ptr() as *mut u32)) as usize,
        ((second.as_mut_ptr() as *mut u32)) as usize,
    ));
    call1(FN_8006CD40, actor as u32);

    let delta = call0_ret_f64(crate::platform::rel(FN_80A91D70));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x((crate::game::layouts::DBaseActor::at(actor as usize).pos().x() as f64 + delta) as f32);

    platform::in_frame(crate::platform::rel(0x80A9_23B0u32), || fn_80a923b0(
        f32::from_bits(*first) as f64,
        f32::from_bits(*second) as f64,
        actor,
    ));

    let mut crossed = false;
    if crate::game::layouts::DaEnJugem::at(actor as usize).unk_724() == 0 {
        if crate::game::layouts::DaEnJugem::at(actor as usize).unk_6f8() < crate::game::layouts::DBaseActor::at(actor as usize).pos().y() {
            crossed = true;
        }
    } else if crate::game::layouts::DBaseActor::at(actor as usize).pos().y() < crate::game::layouts::DaEnJugem::at(actor as usize).unk_6f8() {
        crossed = true;
    }

    if crossed {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2EAD0))));
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(crate::game::layouts::DaEnJugem::at(actor as usize).unk_6f8().to_bits()));
        switch_state(actor, crate::platform::rel(STATE_80B73FB8));
    }

    call1(crate::platform::rel(FN_80A91F40), actor as u32);
    let holder_vtable = crate::game::layouts::DaEnJugem::at(actor as usize).unk_548() as usize;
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
    crate::game::layouts::DaEnJugem::at(actor as usize).set_unk_727(0);

    let reference = platform::read_u32(DAT_80429E00) as usize;
    let mid_line =
        read_f32(reference + 0x38) + read_f32(reference + 0x40) * read_f32(crate::platform::rel(DAT_80B2EB04));
    if crate::game::layouts::DBaseActor::at(actor as usize).pos().x() > mid_line {
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2EAB4))));
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2EAB0))));
    }

    let height_step =
        (read_f32(crate::platform::rel(DAT_80B2EB0C)) + crate::game::layouts::DBaseActor::at(actor as usize).pos().z()) * read_f32(crate::platform::rel(DAT_80B2EB10));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(actor as usize).speed_target().x());
    crate::game::layouts::DBaseActor::at(actor as usize).set_accel(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2EB08))));
    crate::game::layouts::DaEnJugem::at(actor as usize).set_unk_700(height_step);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2EB14))));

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
    platform::in_frame(crate::platform::rel(0x80A9_2320u32), || fn_80a92320(
        actor,
        ((first.as_mut_ptr() as *mut u32)) as usize,
        ((second.as_mut_ptr() as *mut u32)) as usize,
    ));
    call1(FN_8006CD90, actor as u32);
    call1(FN_8006CD40, actor as u32);

    let delta = call0_ret_f64(crate::platform::rel(FN_80A91D70));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x((crate::game::layouts::DBaseActor::at(actor as usize).pos().x() as f64 + delta) as f32);

    if crate::game::layouts::DBaseActor::at(actor as usize).speed().x() == crate::game::layouts::DBaseActor::at(actor as usize).speed_target().x() {
        let frame = crate::game::layouts::DaEnJugem::at(actor as usize).unk_727();
        if frame < 3 {
            crate::game::layouts::DaEnJugem::at(actor as usize).set_unk_727(frame + 1);
        }

        let reference = platform::read_u32(DAT_80429E00) as usize;
        let mid_line =
            read_f32(reference + 0x38) + read_f32(reference + 0x40) * read_f32(crate::platform::rel(DAT_80B2EB04));
        if crate::game::layouts::DBaseActor::at(actor as usize).pos().x() > mid_line {
            crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2EAB4))));
        } else {
            crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2EAB0))));
        }

        let floor = read_f32(crate::platform::rel(DAT_80B2EB18));
        let mut step = crate::game::layouts::DBaseActor::at(actor as usize).accel() - floor;
        crate::game::layouts::DBaseActor::at(actor as usize).set_accel(step);
        if step < floor {
            crate::game::layouts::DBaseActor::at(actor as usize).set_accel(floor);
        }
    }

    platform::in_frame(crate::platform::rel(0x80A9_23B0u32), || fn_80a923b0(
        f32::from_bits(*first) as f64,
        f32::from_bits(*second) as f64,
        actor,
    ));

    let per_frame = read_f32(crate::platform::rel(DAT_80B2EB10));
    let mut height = crate::game::layouts::DBaseActor::at(actor as usize).pos().z() + crate::game::layouts::DaEnJugem::at(actor as usize).unk_700();
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(height);
    let mut speed = (crate::game::layouts::DBaseActor::at(actor as usize).scale().x() + per_frame) as f64;

    if crate::game::layouts::DaEnJugem::at(actor as usize).unk_6fc() <= height {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(crate::game::layouts::DaEnJugem::at(actor as usize).unk_6fc());
    }

    let cap = read_f32(crate::platform::rel(DAT_80B2EA7C)) as f64;
    if cap < speed {
        speed = cap;
        if crate::game::layouts::DaEnJugem::at(actor as usize).unk_727() == 3 {
            crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(crate::game::layouts::DaEnJugem::at(actor as usize).unk_6fc());
            switch_state(actor, crate::platform::rel(STATE_80B73FB8));
            speed = cap;
        }
    }

    call1(crate::platform::rel(FN_80A91F40), actor as u32);
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(speed as f32);
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(speed as f32);
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(speed as f32);

    let holder_vtable = crate::game::layouts::DaEnJugem::at(actor as usize).unk_548() as usize;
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
    let contact = platform::in_frame(crate::platform::rel(0x80A9_2320u32), || fn_80a92320(
        actor,
        ((first.as_mut_ptr() as *mut u32)) as usize,
        ((second.as_mut_ptr() as *mut u32)) as usize,
    ));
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
    platform::in_frame(crate::platform::rel(0x80A9_21F0u32), || fn_80a921f0(actor, variant as i32));
    crate::game::layouts::DBaseActor::at(actor as usize).set_accel(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2EB18))));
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
    let contact = platform::in_frame(crate::platform::rel(0x80A9_2320u32), || fn_80a92320(
        actor,
        ((first.as_mut_ptr() as *mut u32)) as usize,
        ((second.as_mut_ptr() as *mut u32)) as usize,
    ));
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
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x((crate::game::layouts::DBaseActor::at(actor as usize).pos().x() as f64 + delta) as f32);
    call1(FN_8006DB30, (actor + 0x1EC) as u32);

    if crate::game::layouts::DBaseActor::at(actor as usize).speed().x() == crate::game::layouts::DBaseActor::at(actor as usize).speed_target().x() {
        platform::in_frame(crate::platform::rel(0x80A9_21F0u32), || fn_80a921f0(actor, variant));
    }

    platform::in_frame(crate::platform::rel(0x80A9_23B0u32), || fn_80a923b0(
        f32::from_bits(*first) as f64,
        f32::from_bits(*second) as f64,
        actor,
    ));

    if crate::game::layouts::DaEnJugem::at(actor as usize).unk_704() == 1 && crate::game::layouts::DEn::at(actor as usize).unk_438() as i16 != 0 {
        switch_state(actor, crate::platform::rel(STATE_80B73FF8));
    } else if ((platform::read_u32(actor + 4) >> 4) & 1) == 0
        || crate::game::layouts::DEn::at(actor as usize).unk_438() as i16 == 0
    {
        call1(crate::platform::rel(FN_80A91F40), actor as u32);
        let holder_vtable = crate::game::layouts::DaEnJugem::at(actor as usize).unk_548() as usize;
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
    let contact = platform::in_frame(crate::platform::rel(0x80A9_2320u32), || fn_80a92320(
        actor,
        ((first.as_mut_ptr() as *mut u32)) as usize,
        ((second.as_mut_ptr() as *mut u32)) as usize,
    ));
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
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x((crate::game::layouts::DBaseActor::at(actor as usize).pos().x() as f64 + delta) as f32);
    call1(FN_8006DB30, (actor + 0x1EC) as u32);

    platform::in_frame(crate::platform::rel(0x80A9_23B0u32), || fn_80a923b0(
        f32::from_bits(*first) as f64,
        f32::from_bits(*second) as f64,
        actor,
    ));

    call1(crate::platform::rel(FN_80A91F40), actor as u32);
    let holder_vtable = crate::game::layouts::DaEnJugem::at(actor as usize).unk_548() as usize;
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
    if crate::game::layouts::DBaseActor::at(actor as usize).scale().x() < cap {
        let mut speed = crate::game::layouts::DBaseActor::at(actor as usize).scale().x() + read_f32(crate::platform::rel(DAT_80B2EB1C));
        if cap < speed {
            speed = cap;
        }
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(speed);
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(speed);
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(speed);
    }

    let zero = read_f32(crate::platform::rel(DAT_80B2EAD0)) as f64;
    if zero != crate::game::layouts::DBaseActor::at(actor as usize).speed().x() as f64 {
        call3_f64_f64(
            FN_8015F470,
            zero,
            read_f32(crate::platform::rel(DAT_80B2EB20)) as f64,
            (actor + 0xE8) as u32,
        );
    }
    if zero != crate::game::layouts::DBaseActor::at(actor as usize).speed().y() as f64 {
        call3_f64_f64(
            FN_8015F470,
            zero,
            read_f32(crate::platform::rel(DAT_80B2EB20)) as f64,
            (actor + 0xEC) as u32,
        );
    }

    call1(FN_8006CD40, actor as u32);

    if read_f32(crate::platform::rel(DAT_80B2EAD0)) == crate::game::layouts::DBaseActor::at(actor as usize).speed().y()
        && crate::game::layouts::DaEnJugem::at(actor as usize).unk_710() != 0
    {
        let event = platform::read_u32(DAT_80429D40) as usize;
        let drift = read_f32(crate::platform::rel(DAT_80B2EB24));
        if platform::read_i32(event + 0x38) == 0 {
            crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + drift);
        } else {
            crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(crate::game::layouts::DBaseActor::at(actor as usize).pos().y() - drift);
        }
    }

    if crate::game::layouts::DaEnJugem::at(actor as usize).unk_720() == 0 {
        let mut angle = crate::platform::GuestLocal::new( (crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16) as i16);
        call3(FN_8015F4F0, ((angle.as_mut_ptr() as *mut i16)) as u32, 0, 0xC0);
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((*angle as u16) as i16);
    } else {
        let timer = crate::game::layouts::DaEnJugem::at(actor as usize).unk_720() as i16;
        crate::game::layouts::DaEnJugem::at(actor as usize).set_unk_720(timer.wrapping_sub(1) as u16);
    }

    let holder_vtable = crate::game::layouts::DaEnJugem::at(actor as usize).unk_548() as usize;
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
    let index = crate::game::layouts::DaEnJugem::at(actor as usize).unk_726() as i8 as i32;
    let player = if crate::game::layouts::DaEnJugem::at(actor as usize).unk_70c() == 0 {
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
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(position[0]));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(position[1]));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(position[2]));

    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((platform::read_u16(player + 0x100)) as i16);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((platform::read_u16(player + 0x102)) as i16);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((platform::read_u16(player + 0x104)) as i16);
    crate::game::layouts::DActor::at(actor as usize).set_facing(platform::read_u8(player + 0x348));

    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2EB28))));
    crate::game::layouts::DaEnJugem::at(actor as usize).set_unk_710(1);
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
    let index = crate::game::layouts::DaEnJugem::at(actor as usize).unk_726() as i8 as i32;
    let player = if crate::game::layouts::DaEnJugem::at(actor as usize).unk_70c() == 0 {
        call1(FN_8005F900, index as u32) as usize
    } else {
        call1(FN_8005FA60, index as u32) as usize
    };

    if player != 0 {
        call1(FN_8004A790, player as u32);
    }
    crate::game::layouts::DaEnJugem::at(actor as usize).set_unk_726(0xFF);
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
            // `fctiwz` gives 0x80000000 for NaN; the `as` cast would give 0.
            let y = read_f32(player + 0xB0);
            let truncated = if y.is_nan() { i32::MIN } else { y as i32 } & !0xF;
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


/// Allocates and constructs the `0x728`-byte world-map cloud actor.
///
/// The class vtable `0x80B50938` is installed immediately after the base
/// constructor, before the embedded holders; the reset fields at
/// `+0x6D4..+0x6E4` are cleared at the end. The `Wm_en_movecloud` string at
/// `0x80B508F8` and the `jugem`/`cloud` model binder at `0x80A920D0` identify
/// the class, so the label is `// inferred:`.
///
/// # Original
/// - Ghidra: `FUN_80a91640` at `0x80A91640` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91640_FUN_80a91640.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates `0x728` bytes and runs the embedded constructors.
///
/// # Safety
/// The allocator and the embedded constructors must be callable.
///
/// # Confidence
/// high - the size, vtable and every store are explicit; the class label is
/// inferred from the adjacent strings.
pub unsafe fn fn_80a91640() -> usize {
    let actor = call1(FN_801628C0, 0x728) as usize;
    if actor != 0 {
        call1(FN_80094E80, actor as u32);
        platform::write_u32(actor + 0x60, crate::platform::rel(VT_80B50938) as u32);
        call1(FN_80069020, (actor + 0x528) as u32);
        platform::write_u32(actor + 0x544, 0);
        call1(FN_80169CD0, (actor + 0x548) as u32);
        call1(FN_80168D10, (actor + 0x588) as u32);
        platform::write_u32(actor + 0x588, crate::platform::rel(DAT_80B330E0) as u32);
        call1(FN_802D7AA0, (actor + 0x5C0) as u32);
        platform::write_u32(actor + 0x5C0, 0x8032_9958);
        platform::write_u32(actor + 0x6D4, 0);
        platform::write_u32(actor + 0x6D8, 0);
        platform::write_u8(actor + 0x6DC, 0);
        platform::write_u8(actor + 0x6DD, 0);
        platform::write_u32(actor + 0x6E0, 0);
        platform::write_u32(actor + 0x6E4, 0);
    }
    actor
}

/// Toggles the visibility word of the child resolved from `+0x6E8`.
///
/// When bit 4 of the flag word at `+0x4` is set, `0x80162D00` resolves the
/// object id stored at `+0x6E8`. A non-zero result receives `0x00FF` at
/// `+0x500` when the `i16` at `+0x438` is zero, and `0` otherwise. Always
/// returns `1` (the actor-state "handled" value).
///
/// # Original
/// - Ghidra: `FUN_80a91b40` at `0x80A91B40` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91b40_FUN_80a91b40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x728`-byte world-map cloud actor.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// One object lookup and one `u16` store in the resolved child.
///
/// # Safety
/// The child must be live when the lookup succeeds.
///
/// # Confidence
/// high - the flag mask, lookup, two-way store and return are explicit.
pub unsafe fn fn_80a91b40(actor: usize) -> u32 {
    if (platform::read_u32(actor + 4) >> 4) & 1 != 0 {
        let child = call1(FN_80162D00, crate::game::layouts::DaEnJugem::at(actor as usize).unk_6e8()) as usize;
        if child != 0 {
            let value = if crate::game::layouts::DEn::at(actor as usize).unk_438() == 0 {
                0xFF
            } else {
                0
            };
            platform::write_u16(child + 0x500, value);
        }
    }
    1
}

/// Forwards one event to the shared cloud state switch (`0x80A91DA0`).
///
/// The callee takes `(actor, target, mode)`; the caller rejects a null target
/// at `+0x4` before forwarding with mode `0`.
///
/// # Original
/// - Ghidra: `FUN_80a91ea0` at `0x80A91EA0` (20 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91ea0_FUN_80a91ea0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - actor.
/// * `_param_2` - unused second event word.
/// * `param_3` - event record whose `+0x4` word is the target.
///
/// # Side effects
/// Calls the untranslated `0x80A91DA0` state helper.
///
/// # Safety
/// `param_3` must be a readable event record.
///
/// # Confidence
/// high - the null guard and the forward are explicit; the callee body is
/// outside this run and is called by address.
pub unsafe fn fn_80a91ea0(param_1: u32, _param_2: u32, param_3: usize) {
    let target = platform::read_u32(param_3 + 4);
    if target == 0 {
        return;
    }
    // unknown: 0x80A91DA0 is not translated in this pass.
    call3(crate::platform::rel(0x80A9_1DA0), param_1, target, 0);
}

/// Second forwarder to the shared cloud state switch (`0x80A91DA0`).
///
/// Same body as [`fn_80a91ea0`] but forwards mode `1`.
///
/// # Original
/// - Ghidra: `FUN_80a91ec0` at `0x80A91EC0` (20 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91ec0_FUN_80a91ec0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - actor.
/// * `_param_2` - unused second event word.
/// * `param_3` - event record whose `+0x4` word is the target.
///
/// # Side effects
/// Calls the untranslated `0x80A91DA0` state helper.
///
/// # Safety
/// `param_3` must be a readable event record.
///
/// # Confidence
/// high - the null guard and the forward are explicit.
pub unsafe fn fn_80a91ec0(param_1: u32, _param_2: u32, param_3: usize) {
    let target = platform::read_u32(param_3 + 4);
    if target == 0 {
        return;
    }
    // unknown: 0x80A91DA0 is not translated in this pass.
    call3(crate::platform::rel(0x80A9_1DA0), param_1, target, 1);
}

/// Resets the cloud actor for a new state.
///
/// Configures the embedded node at `+0x148` from the ten-word descriptor at
/// `0x80B2EA80` (which also records the actor as its owner), links it, clears
/// the three idle speeds at `+0xE8..+0xF0`, and switches to the descriptor at
/// `0x80B74038`.
///
/// # Original
/// - Ghidra: `FUN_80a92050` at `0x80A92050` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a92050_FUN_80a92050.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - world-map cloud actor.
///
/// # Side effects
/// Fills and links one list node, clears three speed words, switches state.
///
/// # Safety
/// The node, the descriptor and the class vtable must be valid.
///
/// # Confidence
/// high - both node calls, the descriptor and all stores are explicit.
pub unsafe fn fn_80a92050(actor: usize) {
    call3(
        FN_8008C3E0,
        (actor + 0x148) as u32,
        actor as u32,
        crate::platform::rel(DAT_80B2EA80) as u32,
    );
    call1(FN_8008C330, (actor + 0x148) as u32);

    let zero = platform::read_u32(crate::platform::rel(DAT_80B2EAD0));
    platform::write_u32(actor + 0xE8, zero);
    platform::write_u32(actor + 0xEC, zero);
    platform::write_u32(actor + 0xF0, zero);
    switch_state(actor, crate::platform::rel(STATE_80B74038));
}

/// Binds the `jugem`/`cloud` model and the `cloud_wait` clip.
///
/// The sequence matches the wave-9 penguin binder: reset the `+0x528` holder
/// with `0x800690C0` (size `0x20`, heap word `0x80377C48`), load
/// `g3d/jugem.brres` through `0x800DF180`, store the resource at `+0x544`, look
/// up the `jugem` model, bind it at `+0x548` with `0x80169D90` (id `0x20`),
/// finish with `0x80064BD0`, look up `cloud_wait`, bind the pair to `+0x588`
/// with `0x801650D0`, attach the clip with `0x801651F0`, apply the `1.0` blend
/// through `0x80169F80` and close the holder with `0x800690E0`.
///
/// # Original
/// - Ghidra: `FUN_80a920d0` at `0x80A920D0` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a920d0_FUN_80a920d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - world-map cloud actor whose model is being created.
///
/// # Side effects
/// Allocates/loads model assets and initialises four holders.
///
/// # Safety
/// The actor and the resource manager at `0x8042A038` must be valid.
///
/// # Confidence
/// high - the asset strings, ids, stores and helper calls are explicit.
pub unsafe fn fn_80a920d0(actor: usize) {
    call5(
        FN_800690C0,
        (actor + 0x528) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let resource = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(STR_80B50918) as u32,
        crate::platform::rel(STR_80B50908) as u32,
    );
    platform::write_u32(actor + 0x544, resource);

    let model = call2(FN_80239E30, (actor + 0x544) as u32, crate::platform::rel(STR_80B50920) as u32);
    let mut model_slot = crate::platform::GuestLocal::new( [model, 0, 0, 0]);
    call6(
        FN_80169D90,
        (actor + 0x548) as u32,
        model_slot.as_mut_ptr() as u32,
        (actor + 0x528) as u32,
        0x20,
        1,
        0,
    );
    call1(FN_80064BD0, (actor + 0x548) as u32);

    let mut clip = call2(FN_8023A0B0, (actor + 0x544) as u32, crate::platform::rel(STR_80B50928) as u32);
    let pair = crate::platform::GuestLocal::new( [model, clip]);
    let clip_slot = crate::platform::GuestLocal::new( [clip]);
    call5(
        FN_801650D0,
        (actor + 0x588) as u32,
        pair.as_ptr() as u32,
        clip_slot.as_ptr() as u32,
        (actor + 0x528) as u32,
        0,
    );

    let clip_ids = crate::platform::GuestLocal::new( [clip]);
    call4(
        FN_801651F0,
        (actor + 0x588) as u32,
        (actor + 0x548) as u32,
        clip_ids.as_ptr() as u32,
        0,
    );

    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(DAT_80B2EAE0)) as f64,
        (actor + 0x548) as u32,
        (actor + 0x588) as u32,
    );
    call1(FN_800690E0, (actor + 0x528) as u32);
}

/// Stores the facing word at `+0xF4` from the player/reference side test.
///
/// The reference X is `0x800B30C0()` (the reference object's
/// `+0x38 + +0x40 * 0.5` midpoint). The player's X is compared with that
/// midpoint widened by [`DAT_80B2EAE4`] (`24.0`): inside the band the side
/// is `reference < actor.x`, otherwise the actor's own X decides. The result
/// selects `+2.0` (index `0`) or `-2.0` (index `1`) from the table at
/// [`DAT_80B2EAB0`].
///
/// # Original
/// - Ghidra: `FUN_80a921f0` at `0x80A921F0` (204 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a921f0_FUN_80a921f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - carrier object; `+0xAC` is its X.
/// * `player_index` - signed player index (the export passes a `char`).
///
/// # Side effects
/// Writes the `+0xF4` word.
///
/// # Safety
/// The player returned by `0x8005F900` must exist; the export has no null
/// test.
///
/// # Confidence
/// high - every comparison, both tables and the store are explicit.
pub unsafe fn fn_80a921f0(actor: usize, player_index: i32) {
    let player = call1(FN_8005F900, player_index as u32) as usize;
    let reference = call0_ret_f64(FN_800B30C0);
    let margin = read_f32(crate::platform::rel(DAT_80B2EAE4)) as f64;
    let player_x = read_f32(player + 0xAC);
    let actor_x = read_f32(actor + 0xAC);

    let side: u32 = if player_x <= (reference - margin) as f32 {
        (actor_x > (reference + margin) as f32) as u32
    } else if player_x >= (reference + margin) as f32 {
        (actor_x > (reference - margin) as f32) as u32
    } else {
        (actor_x as f64 > reference) as u32
    };

    platform::write_u32(
        actor + 0xF4,
        platform::read_u32(crate::platform::rel(DAT_80B2EAB0) + side as usize * 4),
    );
}

/// Decrements the `+0x708` countdown and advances the `+0x722` flags.
///
/// While the countdown is below `0x5A` the byte at `+0x124` mirrors bit 1 of
/// `+0x722`, the flag word is incremented, and the function reports `1` once
/// the countdown reaches zero.
///
/// # Original
/// - Ghidra: `FUN_80a922c0` at `0x80A922C0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a922c0_FUN_80a922c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - carrier object holding the countdown and flags.
///
/// # Returns
/// `1` when the countdown has expired, `0` otherwise.
///
/// # Side effects
/// Writes `+0x708`, `+0x124` and `+0x722`.
///
/// # Safety
/// `actor` must be a live carrier object.
///
/// # Confidence
/// high - the two branches and all three stores are explicit.
pub unsafe fn fn_80a922c0(actor: usize) -> u32 {
    let countdown = platform::read_i32(actor + 0x708) - 1;
    platform::write_i32(actor + 0x708, countdown);

    if countdown < 0x5A {
        let flags = platform::read_u16(actor + 0x722) as i16;
        if (flags & 2) == 0 {
            platform::write_u8(actor + 0x124, 0);
        } else {
            platform::write_u8(actor + 0x124, 1);
        }
        platform::write_u16(actor + 0x722, flags.wrapping_add(1) as u16);
        // observed: the export re-reads `+0x708` for the expiry test.
        if platform::read_i32(actor + 0x708) < 1 {
            return 1;
        }
    }
    0
}

/// Returns the actor the carrier is touching and its two proximity words.
///
/// `0x80064740` writes a two-word block (the closest contact and its
/// distance); when it reports a contact the two outputs receive that block,
/// otherwise both receive `0.0`.
///
/// # Original
/// - Ghidra: `FUN_80a92320` at `0x80A92320` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a92320_FUN_80a92320.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - carrier object whose position is queried.
/// * `first_out` - address of the first output word, or `0`.
/// * `second_out` - address of the second output word, or `0`.
///
/// # Returns
/// The contact actor, or `0`. The export declares `void`, but all three call
/// sites in this pass dereference the result through the class vtable at
/// `+0x60`, so the register is part of the contract (`// inferred:`).
///
/// # Side effects
/// Writes the two output words when they are non-null.
///
/// # Safety
/// `actor` must be live; `first_out`/`second_out` must be writable or `0`.
///
/// # Confidence
/// medium - the flow is explicit; the return value is recovered from the
/// caller shape, not from the callee signature.
pub unsafe fn fn_80a92320(actor: usize, first_out: usize, second_out: usize) -> usize {
    let mut scratch = crate::platform::GuestLocal::new( [0u32; 2]);
    let contact = call2(FN_80064740, actor as u32, scratch.as_mut_ptr() as u32) as usize;

    if contact == 0 {
        let zero = platform::read_u32(crate::platform::rel(DAT_80B2EAD0));
        if first_out != 0 {
            platform::write_u32(first_out, zero);
        }
        if second_out != 0 {
            platform::write_u32(second_out, zero);
        }
    } else {
        if first_out != 0 {
            platform::write_u32(first_out, scratch[0]);
        }
        if second_out != 0 {
            platform::write_u32(second_out, scratch[1]);
        }
    }
    contact
}

/// Steps the `+0x102` yaw from the two proximity words.
///
/// The export branches on `DAT_80B2EA78 == DAT_80B2EAD0`, which is `0.0 ==
/// 0.0` with the shipped data, so the first branch is the one that runs: the
/// angle comes from `0x801611C0(first, -second)` and is written through
/// `0x8015F2E0`. The second branch is kept because the compare is real code:
/// it steps the current `+0x102` angle by `+/-0x4000` through `0x8015F4F0`.
///
/// # Original
/// - Ghidra: `FUN_80a923b0` at `0x80A923B0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a923b0_FUN_80a923b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `first` - first proximity word (already widened to `f64`).
/// * `second` - second proximity word (already widened to `f64`).
/// * `actor` - carrier object; `+0x102` is the yaw.
///
/// # Side effects
/// Writes `+0x102`.
///
/// # Safety
/// `actor` must be live. `0x8015F2E0`/`0x8015F4F0` are called by address.
///
/// # Confidence
/// high - the compare, both branches and the two angle helpers are explicit;
/// only the meaning of the two words is unknown.
pub unsafe fn fn_80a923b0(first: f64, second: f64, actor: usize) {
    if read_f32(crate::platform::rel(DAT_80B2EA78)) == read_f32(crate::platform::rel(DAT_80B2EAD0)) {
        let angle = call2_f64_f64(FN_801611C0, first, -second);
        call4(
            FN_8015F2E0,
            (actor + 0x102) as u32,
            angle as i32 as u32,
            0x10,
            0x200,
        );
    } else {
        let delta: i32 = if read_f32(actor + 0xE8) < read_f32(crate::platform::rel(DAT_80B2EAD0)) {
            0x4000
        } else {
            -0x4000
        };
        let mut angle = crate::platform::GuestLocal::new( platform::read_u16(actor + 0x102) as i16);
        call3(FN_8015F4F0, ((angle.as_mut_ptr() as *mut i16)) as u32, delta as u32, 0x100);
        platform::write_u16(actor + 0x102, *angle as u16);
    }
}

/// Arms a linked node: clears its first flag and, for a positive count, runs
/// the second registration step.
///
/// # Original
/// - Ghidra: `FUN_80a93990` at `0x80A93990` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a93990_FUN_80a93990.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - object to arm; `0` is returned unchanged.
/// * `count` - only a positive value runs `0x802B9280`.
///
/// # Returns
/// `node`, or `0`.
///
/// # Side effects
/// `0x8015F800(node, 0)` and, when `count > 0`, `0x802B9280(node)`.
///
/// # Safety
/// `node` must be a live object when non-zero.
///
/// # Confidence
/// high - both calls and the `count > 0` test are explicit.
pub unsafe fn fn_80a93990(node: usize, count: i32) -> usize {
    if node != 0 {
        call2(FN_8015F800, node as u32, 0);
        if 0 < count {
            call1(FN_802B9280, node as u32);
        }
    }
    node
}

/// Rebuilds the world-map cloud actor's `+0x7C` matrix and probes node 0 of
/// the `+0x548` holder.
///
/// The position is rotated by the three angles at `+0x100..+0x104`. When the
/// `+0x394` controller's current state is `0x80B74078` **and** the `+0x70C`
/// mode word is `1`, the pitch halfword is halved before the matrix is built.
/// The matrix is then copied into the `+0x548` holder, the holder is placed at
/// `+0x464..+0x46C` and committed, and node 0's translation is stored at
/// `+0x6EC..+0x6F4`.
///
/// # Original
/// - Ghidra: `FUN_80a91bb0` at `0x80A91BB0` (352 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91bb0_FUN_80a91bb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: world-map cloud actor; angles `+0x100..+0x104`, matrix `+0x7C`.
///
/// # Side effects
/// Rewrites `+0x7C`, the `+0x548` holder and `+0x6EC..+0x6F4`.
///
/// # Safety
/// `actor` and the `+0x394` sub-object must be live and the holder valid.
///
/// # Confidence
/// medium - every call, angle store and matrix index is literal; the
/// `+0x70C == 1` pitch rule and the `+0x394` state test are inferred from the
/// neighbouring contact helpers.
pub unsafe fn fn_80a91bb0(actor: usize) {
    let mut position = [
        read_f32(actor + 0xAC),
        read_f32(actor + 0xB0),
        read_f32(actor + 0xB4),
    ];
    let yaw = platform::read_u16(actor + 0x100);
    let mut pitch = platform::read_u16(actor + 0x102) as i16;
    let roll = platform::read_u16(actor + 0x104);

    if state_has_name(controller_state(actor + 0x394), crate::platform::rel(W118_STATE_80B74078)) != 0
        && platform::read_u32(actor + 0x70C) == 1
    {
        pitch >>= 1;
    }

    call4_f64x3(
        W118_FN_801C0BD0,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        (actor + 0x7C) as u32,
    );

    // 0x8016EDD0/ECB0/EEF0 each take the matrix and one halfword.
    let mut value = crate::platform::GuestLocal::new( [pitch as u16]);
    call2(
        W118_FN_8016EDD0,
        (actor + 0x7C) as u32,
        value.as_mut_ptr() as u32,
    );
    let mut value = crate::platform::GuestLocal::new( [yaw]);
    call2(
        W118_FN_8016ECB0,
        (actor + 0x7C) as u32,
        value.as_mut_ptr() as u32,
    );
    let mut value = crate::platform::GuestLocal::new( [roll]);
    call2(
        W118_FN_8016EEF0,
        (actor + 0x7C) as u32,
        value.as_mut_ptr() as u32,
    );

    call2(
        W118_FN_8016A170,
        (actor + 0x548) as u32,
        (actor + 0x7C) as u32,
    );
    let mut vector = crate::platform::GuestLocal::new( [
        platform::read_u32(actor + 0x464),
        platform::read_u32(actor + 0x468),
        platform::read_u32(actor + 0x46C),
    ]);
    call2(
        W118_FN_8016A150,
        (actor + 0x548) as u32,
        vector.as_mut_ptr() as u32,
    );
    call2(W118_FN_8016A1A0, (actor + 0x548) as u32, 0);

    let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
    call3(
        W118_FN_80168180,
        (actor + 0x548) as u32,
        0,
        matrix.as_mut_ptr() as u32,
    );
    platform::write_u32(actor + 0x6EC, matrix[3]);
    platform::write_u32(actor + 0x6F0, matrix[7]);
    platform::write_u32(actor + 0x6F4, matrix[11]);
}

/// Returns the cloud actor's height above the stage ground.
///
/// Same computation as [`fn_80a98dc0`]: the `0x80429E00` reference object's
/// `+0x38` minus the `0x80429DD0` grid object's `+0x8FEA8`.
///
/// # Original
/// - Ghidra: `FUN_80a91d70` at `0x80A91D70` (36 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91d70_FUN_80a91d70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `(reference[+0x38] - grid[+0x8FEA8]) as f64`.
///
/// # Side effects
/// None; two global reads.
///
/// # Safety
/// Both global pointers must reference live objects.
///
/// # Confidence
/// high - the two pointer dereferences and the subtraction are explicit.
pub unsafe fn fn_80a91d70() -> f64 {
    let reference = platform::read_u32(DAT_80429E00) as usize;
    let grid = platform::read_u32(DAT_80429DD0) as usize;
    (read_f32(reference + 0x38) - read_f32(grid + 0x8FEA8)) as f64
}

/// Records one contact on the cloud actor and enters the `0x80B74078` state.
///
/// The guard is the `+0x394` controller state compared with `0x80B74038`. On a
/// match the contacting actor's class byte (first byte of the name returned by
/// its `+0x60` vtable slot `+0x6C`) is used to clear one per-side word at
/// `+0x504 + class * 2`. If `0x8004A6A0` then reports that the pair really
/// touched, the class byte is latched at `+0x726`, the mode word `+0x70C` is
/// written, the local helper [`fn_80a91d10`] runs and the state
/// switches to `0x80B74078`.
///
/// # Original
/// - Ghidra: `FUN_80a91da0` at `0x80A91DA0` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91da0_FUN_80a91da0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: cloud actor whose state machine is being gated.
/// - `target`: contacting actor.
/// - `mode`: value stored at `+0x70C`.
///
/// # Returns
/// `1` when the state matched (whether or not the contact was accepted),
/// `0` otherwise.
///
/// # Side effects
/// May clear one `+0x504` word, write `+0x726`/`+0x70C`, call
/// [`fn_80a91d10`] and switch state.
///
/// # Safety
/// `target + 0x60` must hold a class vtable; `actor` must be writable.
///
/// # Confidence
/// medium - the flow and the class-byte indexing are literal; `0x8004A6A0`'s
/// role is inferred from the latch it guards.
pub unsafe fn fn_80a91da0(actor: usize, target: usize, mode: u32) -> u32 {
    if state_has_name(controller_state(actor + 0x394), crate::platform::rel(STATE_80B74038)) == 0 {
        return 0;
    }

    let vtable = platform::read_u32(target + 0x60) as usize;
    let name = call1(platform::read_u32(vtable + 0x6C) as usize, target as u32) as usize;
    // observed 0x80A91E28 `extsb r31,r31` + 0x80A91E2C `rlwinm r0,r31,1,0,30`: the
    // class byte indexes the halfword array signed.
    let class = platform::read_u8(name) as i8 as isize;
    platform::write_u16((actor as isize + class * 2 + 0x504) as usize, 0);

    if call2(W118_FN_8004A6A0, target as u32, actor as u32) != 0 {
        platform::write_u8(actor + 0x726, class as u8);
        platform::write_u32(actor + 0x70C, mode);
        // observed: 0x80A91D10 spawns `Wm_mr_cloud_on` at `actor + 0x6EC`.
        call1(crate::platform::rel(W118_FN_80A91D10), actor as u32);
        switch_state(actor, crate::platform::rel(W118_STATE_80B74078));
    }
    1
}

/// Resets the cloud actor when no live actor is waiting for it.
///
/// The body walks the `0x801625B0` live-actor list. If the list is empty, or if
/// any entry is in state `0x80B74174` (or in `0x80B74134`, or has its `+0x814`
/// word set), the shared reset [`fn_80a92050`] runs. The receiver arrives in
/// `r3` (`mr r26,r3`).
///
/// # Original
/// - Ghidra: `FUN_80a91f40` at `0x80A91F40` (260 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91f40_FUN_80a91f40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_26` prologue call (`0x802DCD70`) and the
///   `_restgpr_26` epilogue call (`0x802DCDBC`); the receiver is the incoming
///   `r3` (`mr r26,r3`).
///
/// # Arguments
/// - `actor`: the cloud actor, passed in `r3`.
///
/// # Side effects
/// May rewrite the actor's state, node and three speed words through
/// [`fn_80a92050`].
///
/// # Safety
/// The list entries must be live actors with a `+0x394` controller.
///
/// # Confidence
/// medium - the loop, both name tests and the `+0x814` test are literal.
pub unsafe fn fn_80a91f40(actor: usize) {
    let mut any = false;
    let mut blocked = false;

    // observed: `r3` (this) passes straight through to 0x801625B0.
    let mut node = call1(W118_FN_801625B0, actor as u32) as usize;
    if node != 0 {
        any = true;
        loop {
            if state_has_name(controller_state(node + 0x394), crate::platform::rel(W118_STATE_80B74174)) != 0 {
                blocked = true;
            } else if state_has_name(controller_state(node + 0x394), crate::platform::rel(STATE_80B74134)) != 0
                || platform::read_u32(node + 0x814) != 0
            {
                blocked = true;
            }
            node = call1(W118_FN_801625D0, node as u32) as usize;
            if node == 0 {
                break;
            }
        }
    }

    if !any || blocked {
        platform::in_frame(crate::platform::rel(0x80A9_2050u32), || fn_80a92050(actor));
    }
}

/// Fifth `0x802DCBFC` state trampoline, `+0x18` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a93ab0` at `0x80A93AB0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a93ab0_FUN_80a93ab0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x18`.
///
/// # Safety
/// The hidden `r12` this-adjustor must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80a93ab0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Sixth `0x802DCBFC` state trampoline, `+0x24` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a93ae0` at `0x80A93AE0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a93ae0_FUN_80a93ae0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x24`.
///
/// # Safety
/// The hidden `r12` this-adjustor must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80a93ae0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Spawns the `Wm_mr_cloud_on` effect at the actor's `+0x6EC` node.
///
/// # Original
/// - Ghidra: `FUN_80a91d10` at `0x80A91D10` (32 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91d10_FUN_80a91d10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x6EC` is the node/position handed to the effect spawner.
///
/// # Side effects
/// Calls `0x8016C890(0x80B508E8, 0, this + 0x6EC, 0, 0)` and returns through the
/// callee's tail.
///
/// # Safety
/// The actor and the effect system must be live.
///
/// # Confidence
/// high - the name literal, the four zero/immediate arguments and the `+0x6EC`
/// displacement are literal. Ghidra stopped at the out-of-REL tail `b`, which is
/// why the export is `halt_baddata`; the stream itself is intact.
pub unsafe fn fn_80a91d10(this: usize) {
    // observed: tail `b 0x8016C890`; `r3` is the address of the name string.
    let _ = call5(
        W135_FN_8016C890,
        crate::platform::rel(W135_STR_80B508E8) as u32,
        0,
        (this + 0x6EC) as u32,
        0,
        0,
    );
}

// --- 130c.1 `0x80A91D30` `Wm_en_movecloud` tail emit ------------------------

/// Emits the `Wm_en_movecloud` render item once the `+0x708` counter reaches
/// `0x5A`.
///
/// The body is one guard plus a tail call: after the counter passes `90` it
/// loads the `+0x5C0` holder's vtable slot `+0xA0` and branches into it with
/// the holder, the name, no flags, the `+0xAC` position, no rotation and the
/// `+0xDC` scale triple. The 56-byte extent ends exactly at the `bcctr`, so this
/// row is not one of the short-bodies-plus-padding cases.
///
/// # Original
/// - Ghidra: `FUN_80a91d30` at `0x80A91D30` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91d30_FUN_80a91d30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the cloud actor; `+0x708` counter, `+0x5C0` holder, `+0xAC`
///   position and `+0xDC` scale.
///
/// # Side effects
/// One virtual emit call; no writes.
///
/// # Safety
/// `this` and the holder's vtable must be live.
///
/// # Confidence
/// high - the two basic blocks and the `0x4E800420` tail branch are literal;
/// Ghidra's "could not recover jumptable" warning is the tail `bcctr`.
pub unsafe fn fn_80a91d30(this: usize) {
    if crate::game::layouts::DaEnJugem::at(this as usize).unk_708() < 0x5A {
        return;
    }
    let vtable = crate::game::layouts::DaEnJugem::at(this as usize).unk_5c0() as usize;
    call6(
        platform::read_u32(vtable + 0xA0) as usize,
        (this + 0x5C0) as u32,
        crate::platform::rel(0x80B5_08F8),
        0,
        (this + 0xAC) as u32,
        0,
        (this + 0xDC) as u32,
    );
}

// --- 137c.4 `0x80A933E0` `block_cloud` splash request, factory id `0x54` ----

/// Requests one `block_cloud` splash object at `out`.
///
/// The two nibble fields are packed into the `resource` word: `field_a` into
/// bits 20-23 and `field_b` into bits 16-19. The literal masks are wider than
/// the caller uses (`0xFFF` and `0xFFFF`), so the port keeps the exact
/// `rlwinm` masks rather than the caller's 4-bit truncation.
///
/// # Original
/// - Ghidra: `FUN_80a933e0` at `0x80A933E0` (36 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a933e0_FUN_80a933e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `out`: the position the factory reads; the caller passes `&position[0]`.
/// - `field_a`: value packed into resource bits 20-23 (`kind & 0xF` at the
///   only call site).
/// - `field_b`: value packed into resource bits 16-19 (`kind >> 4 & 0xF`).
///
/// # Returns
/// The spawned object returned by `0x80064610` in `r3`.
///
/// # Side effects
/// Tail-branches to the five-argument factory `0x80064610(id, resource, out,
/// 0, 0)`, which allocates and registers one object.
///
/// # Safety
/// `out` must point at three readable `f32` words and the factory must be
/// callable.
///
/// # Confidence
/// high - nine literal instructions, and the packed-word layout is confirmed by
/// the existing caller's argument construction.
pub unsafe fn fn_80a933e0(out: usize, field_a: u32, field_b: u32) -> usize {
    // observed: `rlwinm r4,r4,20,0,11` and `rlwinm r0,r5,16,0,15`.
    let packed = (field_a.wrapping_shl(20) & 0xFFF0_0000) | (field_b.wrapping_shl(16) & 0xFFFF_0000);
    // observed: `li r3,0x54` / `or r5,r6,r6` / `li r6,0` / `li r7,0`.
    call5(FN_80064610, 0x54, packed, out as u32, 0, 0) as usize
}
