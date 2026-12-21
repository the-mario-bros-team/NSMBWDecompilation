//! `daEnPolter_c`: 25 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Initialises a falling state: records the start position, seeds the speed
/// fields and compares the horizontal offset against a global reference point.
///
/// The reference point is the object stored at `0x80429E00`; its `+0x38`,
/// `+0x3C` and `+0x40` fields are used as x, z and scale. `+0x6BE` becomes 1
/// when `x_offset <= 0x80B30E90 * scale`, which the later handlers read as the
/// "already past the edge" flag.
///
/// # Original
/// - Ghidra: `FUN_80ae4680` at `0x80AE4680` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae4680_FUN_80ae4680.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - Pata-family actor starting a fall.
///
/// # Side effects
/// Writes the saved position at `+0x684..+0x68C`, speed fields, `+0x6BE`,
/// advances animation `+0x148`, writes the model block `+0x62C`.
///
/// # Safety
/// The actor and the object at `0x80429E00` must be valid.
///
/// # Confidence
/// high - every offset and constant is explicit; the identity of the
/// `0x80429E00` object is outside this lane.
pub unsafe fn fn_80ae4680(actor: usize) {
    let reference = platform::read_u32(0x8042_9E00) as usize;
    let x = crate::game::layouts::DBaseActor::at(actor as usize).pos().x();
    let gravity = read_f32(crate::platform::rel(0x80B3_0E84));

    crate::game::layouts::DaEnPolter::at(actor as usize).set_unk_684(f32::from_bits(crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits()));
    crate::game::layouts::DaEnPolter::at(actor as usize).set_unk_688(f32::from_bits(crate::game::layouts::DBaseActor::at(actor as usize).pos().y().to_bits()));
    crate::game::layouts::DaEnPolter::at(actor as usize).set_unk_68c(crate::game::layouts::DBaseActor::at(actor as usize).pos().z().to_bits());

    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(gravity);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B3_0E7C))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(gravity);

    let offset_x = x - read_f32(reference + 0x38);
    crate::game::layouts::DaEnPolter::at(actor as usize).set_unk_684(offset_x);
    crate::game::layouts::DaEnPolter::at(actor as usize).set_unk_688(read_f32(reference + 0x3C) - crate::game::layouts::DBaseActor::at(actor as usize).pos().y());

    let scale = read_f32(reference + 0x40);
    crate::game::layouts::DaEnPolter::at(actor as usize).set_unk_6be(0);
    if offset_x <= read_f32(crate::platform::rel(0x80B3_0E90)) * scale {
        crate::game::layouts::DaEnPolter::at(actor as usize).set_unk_6be(1);
    }

    call1(0x8008_C330, (actor + 0x148) as u32);

    let holder = actor + 0x548;
    let vtable = platform::read_u32(holder) as usize;
    call2(
        platform::read_u32(vtable + 0x18) as usize,
        holder as u32,
        (actor + 0x62C) as u32,
    );
    call3(0x8016_6340, (actor + 0x62C) as u32, 0, 0);
    call3_f64(
        0x8016_62F0,
        read_f32(crate::platform::rel(0x80B3_0E84)) as f64,
        (actor + 0x62C) as u32,
        0,
    );
}

/// Falling update: descends by the vertical speed, rotates the model, and
/// switches to the landing state when the floor line is reached.
///
/// The branch on `+0x6B0` selects the wide rotation (`+0x102 += 0x400`,
/// `+0x104 += 0x80`) or one of two narrow rotations (`+0x100` and `+0x104`
/// move by `0x200`/`0x100`) depending on the `+0x6BE` edge flag. The floor
/// comparison uses `0x80B30E74`/`0x80B30E94`.
///
/// # Original
/// - Ghidra: `FUN_80ae4790` at `0x80AE4790` (304 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae4790_FUN_80ae4790.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - falling Pata-family actor.
///
/// # Side effects
/// Writes the height `+0x688`, three angles, and `+0xB0`; may change state
/// through the class vtable `+0xD4`; advances two animation holders.
///
/// # Safety
/// The actor vtables and the object at `0x80429E00` must be valid.
///
/// # Confidence
/// high - the branch table, constants and the two animation calls are explicit.
pub unsafe fn fn_80ae4790(actor: usize) {
    let reference = platform::read_u32(0x8042_9E00) as usize;

    let holder = actor + 0x62C;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x14) as usize, holder as u32);

    crate::game::layouts::DaEnPolter::at(actor as usize).set_unk_688(crate::game::layouts::DaEnPolter::at(actor as usize).unk_688() - crate::game::layouts::DBaseActor::at(actor as usize).speed().y());

    let limit;
    if crate::game::layouts::DaEnPolter::at(actor as usize).unk_6b0() == 0 {
        let yaw = (crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16) as i16;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((yaw.wrapping_add(0x400) as u16) as i16);
        limit = read_f32(crate::platform::rel(0x80B3_0E74));
        let pitch = (crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16) as i16;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((pitch.wrapping_add(0x80) as u16) as i16);
    } else if crate::game::layouts::DaEnPolter::at(actor as usize).unk_6be() == 0 {
        let yaw = (crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16) as i16;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((yaw.wrapping_sub(0x200) as u16) as i16);
        let pitch = (crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16) as i16;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((pitch.wrapping_sub(0x100) as u16) as i16);
        limit = read_f32(crate::platform::rel(0x80B3_0E94));
    } else {
        let yaw = (crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16) as i16;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((yaw.wrapping_add(0x200) as u16) as i16);
        let pitch = (crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16) as i16;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((pitch.wrapping_add(0x100) as u16) as i16);
        limit = read_f32(crate::platform::rel(0x80B3_0E94));
    }

    if crate::game::layouts::DaEnPolter::at(actor as usize).unk_688() <= limit {
        crate::game::layouts::DaEnPolter::at(actor as usize).set_unk_688(limit);
        let class_vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(class_vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(0x80B7_70D0),
        );
    }

    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(read_f32(reference + 0x3C) - crate::game::layouts::DaEnPolter::at(actor as usize).unk_688());

    let tail = actor + 0x658;
    let tail_vtable = platform::read_u32(tail) as usize;
    call1(platform::read_u32(tail_vtable + 0x14) as usize, tail as u32);
}

/// Falling settle: rotates yaw and pitch toward zero and switches state when
/// both stop changing.
///
/// `0x8015F4F0` is called twice, once for `+0x100` and once for `+0x104`, with
/// a mask of `0x800`. Each non-zero return increments the local hit counter;
/// when it reaches two the actor switches through `+0xD4` to `0x80B770D0`.
///
/// # Original
/// - Ghidra: `FUN_80ae48e0` at `0x80AE48E0` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae48e0_FUN_80ae48e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - falling Pata-family actor.
///
/// # Side effects
/// Writes `+0x100` and `+0x104`; may switch state.
///
/// # Safety
/// The actor vtable at `+0x60` must be valid.
///
/// # Confidence
/// high - both angle updates and the counter test are explicit.
pub unsafe fn fn_80ae48e0(actor: usize) {
    let holder = actor + 0x62C;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x14) as usize, holder as u32);

    let mut yaw = crate::platform::GuestLocal::new( [(crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16)]);
    let mut settled = (call3(
        0x8015_F4F0,
        yaw.as_mut_ptr() as u32,
        0,
        0x800,
    ) != 0) as u8;
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((yaw[0]) as i16);

    let mut pitch = crate::platform::GuestLocal::new( [(crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16)]);
    if call3(0x8015_F4F0, pitch.as_mut_ptr() as u32, 0, 0x800) != 0 {
        settled += 1;
    }
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((pitch[0]) as i16);

    if settled == 2 {
        let class_vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(class_vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(0x80B7_70D0),
        );
    }
}

/// Bounce wait: finishes the clip, rotates the model, and drops the actor to
/// the ground line.
///
/// The clip is considered finished when `0x801662E0` returns something other
/// than the `0x80B30EA0` constant; only then is the holder advanced. The state
/// switches when the `+0x500` timer reaches zero.
///
/// # Original
/// - Ghidra: `FUN_80ae4d20` at `0x80AE4D20` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae4d20_FUN_80ae4d20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - Pata-family actor in a bounce state.
///
/// # Side effects
/// Advances `+0x62C`/`+0x658`, writes `+0x102`, `+0x104` and `+0xB0`, and may
/// switch state through `+0xD4`.
///
/// # Safety
/// The animation holders and class vtable must be valid.
///
/// # Confidence
/// high - the clip comparison and all angle increments are explicit.
pub unsafe fn fn_80ae4d20(actor: usize) {
    let reference = platform::read_u32(0x8042_9E00) as usize;
    let current = call2_ret_f32(0x8016_62E0, (actor + 0x62C) as u32, 0);
    if read_f32(crate::platform::rel(0x80B3_0EA0)) != current {
        let holder = actor + 0x62C;
        let vtable = platform::read_u32(holder) as usize;
        call1(platform::read_u32(vtable + 0x14) as usize, holder as u32);
    }

    let yaw = (crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16) as i16;
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((yaw.wrapping_add(0x1800) as u16) as i16);
    let pitch = (crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16) as i16;
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((pitch.wrapping_add(0x1000) as u16) as i16);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(read_f32(reference + 0x3C) - crate::game::layouts::DaEnPolter::at(actor as usize).unk_688());

    if crate::game::layouts::DEn::at(actor as usize).timer_0() == 0 {
        let class_vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(class_vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(0x80B7_7190),
        );
    }

    let tail = actor + 0x658;
    let tail_vtable = platform::read_u32(tail) as usize;
    call1(platform::read_u32(tail_vtable + 0x14) as usize, tail as u32);
}

/// Bounce steer: turns the actor toward the bounce direction while it descends
/// to the ground line.
///
/// The `+0x6BE` edge flag selects the sign of both angle steps (`+0x40` for
/// yaw, `0x1800` for pitch). As in [`fn_80ae4d20`], the clip is advanced only
/// when `0x801662E0` no longer returns `0x80B30EA0`.
///
/// # Original
/// - Ghidra: `FUN_80ae4e20` at `0x80AE4E20` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae4e20_FUN_80ae4e20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - Pata-family actor in a bounce state.
///
/// # Side effects
/// Advances `+0x62C`/`+0x658`, writes `+0xB0` and two angles, and may switch
/// state.
///
/// # Safety
/// The animation holders and class vtable must be valid.
///
/// # Confidence
/// high - all increments and the state target are explicit.
pub unsafe fn fn_80ae4e20(actor: usize) {
    let reference = platform::read_u32(0x8042_9E00) as usize;
    let current = call2_ret_f32(0x8016_62E0, (actor + 0x62C) as u32, 0);
    if read_f32(crate::platform::rel(0x80B3_0EA0)) != current {
        let holder = actor + 0x62C;
        let vtable = platform::read_u32(holder) as usize;
        call1(platform::read_u32(vtable + 0x14) as usize, holder as u32);
    }

    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(read_f32(reference + 0x3C) - crate::game::layouts::DaEnPolter::at(actor as usize).unk_688());

    if crate::game::layouts::DaEnPolter::at(actor as usize).unk_6be() == 0 {
        let yaw = (crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16) as i16;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((yaw.wrapping_add(0x40) as u16) as i16);
        let pitch = (crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16) as i16;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((pitch.wrapping_add(0x1800) as u16) as i16);
    } else {
        let yaw = (crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16) as i16;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((yaw.wrapping_sub(0x40) as u16) as i16);
        let pitch = (crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16) as i16;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((pitch.wrapping_sub(0x1800) as u16) as i16);
    }

    if crate::game::layouts::DEn::at(actor as usize).timer_0() == 0 {
        let class_vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(class_vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(0x80B7_7190),
        );
    }

    let tail = actor + 0x658;
    let tail_vtable = platform::read_u32(tail) as usize;
    call1(platform::read_u32(tail_vtable + 0x14) as usize, tail as u32);
}

/// Collision response: takes the contact actor, builds a horizontal knockback
/// vector and restarts the fall.
///
/// `0x80064740(actor, scratch)` returns the contact actor or zero. The vector
/// from the contact's `+0xAC/+0xB0` to the actor is stored at `+0x690/+0x694`,
/// normalised by `0x80170A00`, then scaled by `0x80B30EA4` into the speed
/// fields. `+0x6AC` is cleared and the `+0x502` timer is set to 10.
///
/// # Original
/// - Ghidra: `FUN_80ae4f10` at `0x80AE4F10` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae4f10_FUN_80ae4f10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - Pata-family actor receiving the hit.
///
/// # Side effects
/// Writes the last contact position, speed fields, `+0x6AC`, `+0x502` and the
/// model transform at `+0x1EC`.
///
/// # Safety
/// `actor` and the contact object returned by `0x80064740` must be valid.
///
/// # Confidence
/// medium - the vector and stores are explicit; Ghidra leaves two scratch
/// locals unused and the `0x80064740` contract is inferred from the call shape.
pub unsafe fn fn_80ae4f10(actor: usize) {
    let mut scratch = crate::platform::GuestLocal::new( [0u8; 8]);
    let contact = call2(0x8006_4740, actor as u32, scratch.as_mut_ptr() as u32) as usize;
    if contact == 0 {
        return;
    }

    let contact_x = read_f32(contact + 0xAC);
    let contact_z = read_f32(contact + 0xB0);

    let mut relative = crate::platform::GuestLocal::new( [0f32; 3]);
    relative[0] = contact_x - crate::game::layouts::DBaseActor::at(actor as usize).pos().x();
    relative[1] = contact_z - crate::game::layouts::DBaseActor::at(actor as usize).pos().y();
    // observed: `0x80AE4F88 stfs f0,0x18(r1)` - the vector's third word is the
    // constant, and `0x80170A00` reads all three (`0x80170A54 lfs 0x8(r31)`).
    relative[2] = read_f32(crate::platform::rel(0x80B3_0E84));

    crate::game::layouts::DaEnPolter::at(actor as usize).set_unk_690(contact_x);
    crate::game::layouts::DaEnPolter::at(actor as usize).set_unk_694(contact_z);
    crate::game::layouts::DaEnPolter::at(actor as usize).set_unk_698(crate::game::layouts::DBaseActor::at(actor as usize).pos().z().to_bits());

    call1(0x8017_0A00, relative.as_mut_ptr() as u32);

    let scale = read_f32(crate::platform::rel(0x80B3_0EA4));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(relative[0] * scale);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(relative[1] * scale);
    // observed: the third component is always the constant, not a vector
    // component; Ghidra also scales a second scratch local that is never read.
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(read_f32(crate::platform::rel(0x80B3_0E84)));

    call5(
        0x8006_D090,
        (actor + 0x1EC) as u32,
        actor as u32,
        crate::platform::rel(0x80B3_0E10),
        0,
        crate::platform::rel(0x80B3_0E1C),
    );
    crate::game::layouts::DaEnPolter::at(actor as usize).set_unk_6ac(0);
    crate::game::layouts::DEn::at(actor as usize).set_timer_1(10);
}

/// Main Pata update: combines the model clip, rotation, yaw steering, hit test
/// and animation advance.
///
/// The clip check and angle increments mirror [`fn_80ae4d20`]/[`fn_80ae4e20`].
/// `0x8006CD40(actor)` runs the shared actor update. When the `+0x502` timer
/// reaches zero, [`fn_80ae41c0`] is called for the hurt/death reaction; the
/// `+0x658` animation holder is advanced last.
///
/// # Original
/// - Ghidra: `FUN_80ae5020` at `0x80AE5020` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae5020_FUN_80ae5020.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - Pata-family actor in its main update state.
///
/// # Side effects
/// Advances both clips, writes two angles, calls the shared actor update, and
/// may start the hurt reaction.
///
/// # Safety
/// The animation holders, model block and class vtable must be valid.
///
/// # Confidence
/// high - every branch and callee is explicit.
pub unsafe fn fn_80ae5020(actor: usize) {
    let current = call2_ret_f32(0x8016_62E0, (actor + 0x62C) as u32, 0);
    if read_f32(crate::platform::rel(0x80B3_0EA0)) != current {
        let holder = actor + 0x62C;
        let vtable = platform::read_u32(holder) as usize;
        call1(platform::read_u32(vtable + 0x14) as usize, holder as u32);
    }

    if crate::game::layouts::DaEnPolter::at(actor as usize).unk_6b0() == 0 {
        let yaw = (crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16) as i16;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((yaw.wrapping_add(0x1800) as u16) as i16);
        let pitch = (crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16) as i16;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((pitch.wrapping_add(0x1000) as u16) as i16);
    } else if crate::game::layouts::DaEnPolter::at(actor as usize).unk_6be() == 0 {
        let yaw = (crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16) as i16;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((yaw.wrapping_add(0x40) as u16) as i16);
        let pitch = (crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16) as i16;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((pitch.wrapping_add(0x1800) as u16) as i16);
    } else {
        let yaw = (crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16) as i16;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((yaw.wrapping_sub(0x40) as u16) as i16);
        let pitch = (crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16) as i16;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((pitch.wrapping_sub(0x1800) as u16) as i16);
    }

    call1(0x8006_CD40, actor as u32);

    if crate::game::layouts::DEn::at(actor as usize).timer_1() == 0 {
        platform::in_frame(crate::platform::rel(0x80AE_41C0u32), || fn_80ae41c0(actor));
    }

    let tail = actor + 0x658;
    let tail_vtable = platform::read_u32(tail) as usize;
    call1(platform::read_u32(tail_vtable + 0x14) as usize, tail as u32);
}

/// Pata state step: switch between the two idle records depending on the
/// direction test.
///
/// The player-box test [`fn_80ae4080`] runs first; when it fails the
/// expiring contact test [`fn_80ae3ed0`] decides between `0x80B77010` and
/// `0x80B77050` on the halfword `+0x6C0`. A positive box test always selects
/// `0x80B77050`.
///
/// # Original
/// - Ghidra: `FUN_80ae4530` at `0x80AE4530` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae4530_FUN_80ae4530.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPata_c` instance.
///
/// # Side effects
/// May change the actor state through virtual slot `+0xD4`.
///
/// # Safety
/// The actor vtable and the player table must be valid.
///
/// # Confidence
/// medium - both calls and the two targets are literal; the exported
/// `FUN_80ae4080()` call has no printed argument, so the actor is passed in
/// `r3` as the call shape requires.
pub unsafe fn fn_80ae4530(actor: usize) {
    let switch_state = platform::read_u32(platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize + 0xD4) as usize;
    if platform::in_frame(crate::platform::rel(0x80AE_4080u32), || fn_80ae4080(actor)) != 0 {
        call2(switch_state, actor as u32, crate::platform::rel(0x80B7_7050));
        return;
    }
    if platform::in_frame(crate::platform::rel(0x80AE_3ED0u32), || fn_80ae3ed0(actor)) != 0 {
        if crate::game::layouts::DaEnPolter::at(actor as usize).unk_6c0() == 0 {
            call2(switch_state, actor as u32, crate::platform::rel(0x80B7_7050));
        } else {
            call2(switch_state, actor as u32, crate::platform::rel(0x80B7_7010));
        }
    }
}

/// Second Pata state step: leave for `0x80B77050` when the player box hits.
///
/// # Original
/// - Ghidra: `FUN_80ae4600` at `0x80AE4600` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae4600_FUN_80ae4600.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPata_c` instance; `+0x500` is an animation counter.
///
/// # Side effects
/// May change the actor state through virtual slot `+0xD4`.
///
/// # Safety
/// The actor vtable and the player table must be valid.
///
/// # Confidence
/// high - the two branches collapse to `box != 0 || counter == 0`, which is
/// exactly what the export prints.
pub unsafe fn fn_80ae4600(actor: usize) {
    let hit = platform::in_frame(crate::platform::rel(0x80AE_4080u32), || fn_80ae4080(actor)) != 0 || crate::game::layouts::DEn::at(actor as usize).timer_0() == 0;
    if hit {
        let switch_state =
            platform::read_u32(platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize + 0xD4) as usize;
        call2(switch_state, actor as u32, crate::platform::rel(0x80B7_7050));
    }
}

// --- 124d. `daEnPolter_c::StateID_Wait` ------------------------------------

/// Runs the `daEnPolter_c::StateID_Wait` hover and steering step.
///
/// The `+0x62C` sub-node ticks first, then the vertical bob: `+0x6BA` advances
/// by `0x240`, `+0x688` receives `+0x6A0 + 8.0 * sin`, and the y becomes the
/// global base height minus that value. With a target from `0x80064740`, the
/// steering state `+0x69C` takes one-pole steps of `0.3` or `1.0` toward the
/// target x outside an `8.0` dead zone, the lateral sweep `+0x6BC` adds `20.0`
/// or `40.0 * cos`, and the mode selects either two angle steps or the full
/// mirror/ramp pair. The `+0x500` gate then suppresses the follow message, and
/// the `+0x658` node ticks last.
///
/// # Original
/// - Ghidra: `FUN_80ae4a50` at `0x80AE4A50` (660 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae4a50_FUN_80ae4a50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x0AC/0x0B0/0x0B4` the position, `+0x0D0/0x0D4/0x0D8`
///   the follow offsets, `+0x500` the gate, `+0x60` the vtable (message slot
///   `0xD4`), `+0x62C`/`+0x658` the two sub-nodes (slot `0x14`), `+0x688` the
///   bob result, `+0x69C` the steering x, `+0x6A0` the bob base,
///   `+0x6B0` the mode word, `+0x6BA` the bob phase and `+0x6BC` the sweep
///   phase.
///
/// # Side effects
/// Writes `+0xB0`, `+0xAC`, `+0x688`, `+0x69C`, `+0x6BA`, `+0x6BC`
/// and two angles; calls `0x80064740`, `fn_80ae4410`, `fn_80ae4380` and vtable
/// slots.
///
/// # Safety
/// The two sub-nodes, the `+0x60` vtable and the `0x80429E00` global must be
/// live. The tail message and the second node tick only run when a target was
/// found.
///
/// # Confidence
/// high - every constant and call is literal. Two specification details were
/// corrected from the stream: the bob step is `8.0` (the same word as the dead
/// zone) and the `+0x500` message plus the `+0x658` tick sit *inside* the
/// target-found branch.
pub unsafe fn fn_80ae4a50(this: usize) {
    let _ = w141_vcall0((this + 0x62C) as u32, 0x14);

    // 1. vertical bob.
    let bob = (crate::game::layouts::DaEnPolter::at(this as usize).unk_6ba() as i16).wrapping_add(0x240);
    crate::game::layouts::DaEnPolter::at(this as usize).set_unk_6ba(bob as u16);
    let theta = w142_qr3_u16(this + 0x6BA) * read_f32(crate::platform::rel(W142_TABLE_80B30DC8) + 0xC0);
    let ramp = crate::game::layouts::DaEnPolter::at(this as usize).unk_6a0()
        + read_f32(crate::platform::rel(W142_TABLE_80B30DC8) + 0xAC) * w141_sin16(theta);
    crate::game::layouts::DaEnPolter::at(this as usize).set_unk_688(ramp);
    let base_y = read_f32(platform::read_u32(DAT_80429E00) as usize + 0x3C);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(base_y - ramp);

    // 2. acquire the target; with none, the body ends here.
    // observed: r4 = r1+0x10, an output slot 0x80064790 fills.
    let mut probe = crate::platform::GuestLocal::at_frame_unwritten(0x10, [0u32; 2]);
    let target = call2(FN_80064740, this as u32, probe.as_mut_ptr() as u32) as usize;
    if target == 0 {
        return;
    }
    let tx = read_f32(target + 0xAC);
    let ty = read_f32(target + 0xB0);
    let tz = read_f32(target + 0xB4);

    let mode = crate::game::layouts::DaEnPolter::at(this as usize).unk_6b0();
    let step = if mode == 0 {
        read_f32(crate::platform::rel(W142_TABLE_80B30DC8) + 0xD4)
    } else {
        read_f32(crate::platform::rel(W142_TABLE_80B30DC8) + 0x44)
    };
    let steer = crate::game::layouts::DaEnPolter::at(this as usize).unk_69c();
    if (steer - tx).abs() > read_f32(crate::platform::rel(W142_TABLE_80B30DC8) + 0xAC) {
        if steer <= tx {
            crate::game::layouts::DaEnPolter::at(this as usize).set_unk_69c(steer + step);
        } else {
            crate::game::layouts::DaEnPolter::at(this as usize).set_unk_69c(steer - step);
        }
    }

    // 3. lateral sweep.
    let sweep = (crate::game::layouts::DaEnPolter::at(this as usize).unk_6bc() as i16).wrapping_add(0x300);
    crate::game::layouts::DaEnPolter::at(this as usize).set_unk_6bc(sweep as u16);
    let theta2 = w142_qr3_u16(this + 0x6BC) * read_f32(crate::platform::rel(W142_TABLE_80B30DC8) + 0xC0);
    let amp = if mode == 0 {
        read_f32(crate::platform::rel(W142_TABLE_80B30DC8) + 0xD0)
    } else {
        read_f32(crate::platform::rel(W142_TABLE_80B30DC8) + 0x40)
    };
    let x = crate::game::layouts::DaEnPolter::at(this as usize).unk_69c() + amp * w141_cos16(theta2);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(x);

    // 4. pitch pair or full follow.
    if mode == 0 {
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((crate::game::layouts::DBaseActor::at(this as usize).angle().y().wrapping_add(0x400) as u16) as i16);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((crate::game::layouts::DBaseActor::at(this as usize).angle().z().wrapping_add(0x80) as u16) as i16);
    } else {
        let p = [
            tx + crate::game::layouts::DBaseActor::at(this as usize).center_offset().x(),
            ty + crate::game::layouts::DBaseActor::at(this as usize).center_offset().y(),
            tz + crate::game::layouts::DBaseActor::at(this as usize).center_offset().z(),
        ];
        let mut d = crate::platform::GuestLocal::new( [
            p[0] - x,
            p[1] - crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
            read_f32(crate::platform::rel(W142_TABLE_80B30DC8) + 0xBC),
        ]);
        let _ = platform::in_frame(crate::platform::rel(0x80AE_4410u32), || fn_80ae4410(this, d.as_mut_ptr() as usize, 0x200));
        platform::in_frame(crate::platform::rel(0x80AE_4380u32), || fn_80ae4380(this));
    }

    if crate::game::layouts::DEn::at(this as usize).timer_0() == 0 {
        let msg = if mode == 0 {
            crate::platform::rel(W142_MSG_80B77110)
        } else {
            crate::platform::rel(W142_MSG_80B77150)
        };
        crate::game::enemies::switch_state(this, msg as usize);
    }
    let _ = w141_vcall0((this + 0x658) as u32, 0x14);
}


/// Pata hurt/death reaction: waits for the collision mask to clear, then
/// spawns a break effect and retires the actor.
///
/// The mode word at `+0x6AC` is a two-step latch. Mode 0 becomes 1 only when
/// `(+0x274 & 0x1FE000)` is zero. Mode 1 waits for the animation query
/// `0x80072BC0` to report a finished clip (bit 15 or any other non-zero bit),
/// then builds a position vector from `+0xAC..+0xB4`, requests effect `0x2EF`
/// and calls the retire helper `0x80064D10(actor, 1)`.
///
/// # Original
/// - Ghidra: `FUN_80ae41c0` at `0x80AE41C0` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae41c0_FUN_80ae41c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPata_c`-block actor; `+0x1EC` is its animation object.
///
/// # Side effects
/// Writes `+0x6AC`, may spawn a map object (`0x80092830`/`0x800925F0`), emits
/// sound/effect `0x2EF`, writes a particle request, and retires the actor.
///
/// # Safety
/// `actor` must be a live actor with the animation object at `+0x1EC`.
///
/// # Confidence
/// high - both latch steps, the bit mask and every call are explicit; the
/// StateID that owns the reaction is not named by the export.
pub unsafe fn fn_80ae41c0(actor: usize) {
    let mode = crate::game::layouts::DaEnPolter::at(actor as usize).unk_6ac() as i32;
    if mode == 0 {
        if crate::game::layouts::DActor::at(actor as usize).bc().unk_88() & 0x001F_E000 == 0 {
            crate::game::layouts::DaEnPolter::at(actor as usize).set_unk_6ac(1);
        }
        return;
    }
    if mode != 1 {
        return;
    }

    let flags = call1(0x8007_2BC0, (actor + 0x1EC) as u32);
    // observed: the export tests bit 15 separately, then any other bit.
    let finished = if flags & 0x8000 == 0 {
        flags != 0
    } else {
        true
    };
    if !finished {
        return;
    }

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    position[0] = crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits();
    position[1] = crate::game::layouts::DBaseActor::at(actor as usize).pos().y().to_bits();
    position[2] = crate::game::layouts::DBaseActor::at(actor as usize).pos().z().to_bits();

    if crate::game::layouts::DaEnPolter::at(actor as usize).unk_6b0() == 1 {
        call4(
            0x8009_2830,
            platform::read_u32(0x8042_9EE8),
            position.as_mut_ptr() as u32,
            6,
            0xFFFF_FFFF,
        );
    } else {
        call4(
            0x8009_25F0,
            platform::read_u32(0x8042_9EE8),
            position.as_mut_ptr() as u32,
            0x302,
            0,
        );
    }

    let mut effect = crate::platform::GuestLocal::new( [0u8; 8]);
    call2(0x8006_A4B0, effect.as_mut_ptr() as u32, (actor + 0xAC) as u32);
    call4(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x2EF,
        effect.as_mut_ptr() as u32,
        0,
    );
    call5(
        0x8006_6630,
        platform::read_u32(0x8042_9D40),
        position.as_mut_ptr() as u32,
        0,
        1,
        0,
    );
    call2(0x8006_4D10, actor as u32, 1);
}

/// Ramps the oscillator word at `+0x6C2` toward a limit, or releases it toward
/// zero when the actor has turned past the target direction.
///
/// `direction == 0` means "facing positive"; the release branch is taken when
/// the yaw at `+0x100` is already non-negative. Otherwise the release branch is
/// taken when the yaw is below `-0xFF`. In the release branch the step is
/// subtracted and clamped at zero; in the ramp branch it is added and clamped
/// at `limit`.
///
/// # Original
/// - Ghidra: `FUN_80ae4300` at `0x80AE4300` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae4300_FUN_80ae4300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose ramp word lives at `+0x6C2`.
/// * `direction` - 0 for positive facing, non-zero for negative.
/// * `limit` - upper clamp for the ramp value.
/// * `step` - signed increment/decrement per call.
///
/// # Side effects
/// Writes the `i16` at `+0x6C2`.
///
/// # Safety
/// `actor` must be a valid actor instance.
///
/// # Confidence
/// high - both clamps and the direction test are explicit.
pub unsafe fn fn_80ae4300(actor: usize, direction: i32, limit: i32, step: i16) {
    let yaw = platform::read_u16(actor + 0x100) as i16;
    let release = if direction == 0 {
        yaw >= 0
    } else {
        yaw < -0xFF
    };

    let current = platform::read_u16(actor + 0x6C2) as i16;
    if release {
        let next = (current as i32 - step as i32) as i16;
        platform::write_u16(actor + 0x6C2, next as u16);
        if next > 0 {
            return;
        }
        platform::write_u16(actor + 0x6C2, 0);
        return;
    }

    let next = (current as i32 + step as i32) as i16;
    platform::write_u16(actor + 0x6C2, next as u16);
    if (next as i32) < limit {
        return;
    }
    platform::write_u16(actor + 0x6C2, (limit as i16) as u16);
}

/// Oscillates the actor yaw at `+0x100` by the ramp value at `+0x6C2`.
///
/// The direction byte at `+0x6C4` selects add or subtract. When the ramp
/// reaches zero the direction flips, so the next call ramps the other way.
///
/// # Original
/// - Ghidra: `FUN_80ae4380` at `0x80AE4380` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae4380_FUN_80ae4380.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose yaw ramp lives at `+0x6C2`.
///
/// # Side effects
/// Calls [`fn_80ae4300`], then writes `+0x100` and possibly `+0x6C4`.
///
/// # Safety
/// `actor` must be a valid actor instance.
///
/// # Confidence
/// high - the add/subtract pair and the direction flip are explicit.
pub unsafe fn fn_80ae4380(actor: usize) {
    let direction = platform::read_u8(actor + 0x6C4) as i32;
    fn_80ae4300(actor, direction, 0x100, 0x10);

    let ramp = platform::read_u16(actor + 0x6C2) as i16;
    if platform::read_u8(actor + 0x6C4) == 0 {
        let yaw = platform::read_u16(actor + 0x100) as i16;
        platform::write_u16(actor + 0x100, yaw.wrapping_add(ramp) as u16);
        if ramp == 0 {
            platform::write_u8(actor + 0x6C4, 1);
        }
    } else {
        let yaw = platform::read_u16(actor + 0x100) as i16;
        platform::write_u16(actor + 0x100, yaw.wrapping_sub(ramp) as u16);
        if ramp == 0 {
            platform::write_u8(actor + 0x6C4, 0);
        }
    }
}

/// Turns the actor toward a world-space direction vector.
///
/// The direction vector is passed as two floats (x at `vector + 0` and z at
/// `vector + 4`). Facing byte `+0x348` mirrors the x/z signs before the yaw
/// helper `0x801611C0` runs. The resulting angle is offset by `-0x8000`, then
/// blended into `+0x104` through `0x8015F4F0`.
///
/// # Original
/// - Ghidra: `FUN_80ae4410` at `0x80AE4410` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae4410_FUN_80ae4410.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose yaw is updated.
/// * `vector` - pointer to two `f32` values (x, z).
/// * `param_3` - blend/mask word forwarded to `0x8015F4F0`.
///
/// # Returns
/// The signed angle offset (`0x801611C0` result minus `0x8000`).
///
/// # Side effects
/// Writes the yaw word at `+0x104`.
///
/// # Safety
/// `vector` must point to at least eight readable bytes.
///
/// # Confidence
/// high - all three values and both calls are explicit; the exact meaning of
/// `0x801611C0` is not established, so it stays an address call.
pub unsafe fn fn_80ae4410(actor: usize, vector: usize, param_3: u32) -> i32 {
    let x = read_f32(vector);
    let z = read_f32(vector + 4);

    let angle = if platform::read_u8(actor + 0x348) == 0 {
        call2_f64_f64(0x8016_11C0, -(x as f64), z as f64) as i16
    } else {
        call2_f64_f64(0x8016_11C0, -(x as f64), -(z as f64)) as i16
    };

    let mut yaw = crate::platform::GuestLocal::new( [platform::read_u16(actor + 0x104)]);
    // observed: `(short)(angle + -0x8000)` is a sign-bit flip on an i16.
    let offset = angle ^ i16::MIN;
    call3(
        0x8015_F4F0,
        yaw.as_mut_ptr() as u32,
        offset as u32,
        param_3,
    );
    platform::write_u16(actor + 0x104, yaw[0]);
    offset as i32
}

/// Advances the two animation holders at `+0x588` and `+0x600` by one frame.
///
/// Both are virtual calls: slot `+0x1C` on the first holder and slot `+0x14`
/// on the second. The export prints no argument list, but the holder address is
/// still live in `r3`, so it is passed explicitly.
///
/// # Original
/// - Ghidra: `FUN_80ae44c0` at `0x80AE44C0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae44c0_FUN_80ae44c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with animation holders at `+0x588` and `+0x600`.
///
/// # Side effects
/// Runs two animation methods; all writes happen inside the callees.
///
/// # Safety
/// Both holder vtables and objects must be valid.
///
/// # Confidence
/// medium - the call flow is explicit; the receiver argument is inferred from
/// the live register because Ghidra prints an empty argument list.
pub unsafe fn fn_80ae44c0(actor: usize) {
    // inferred: both virtual calls receive the holder address that is still
    // live in r3 even though Ghidra prints an empty argument list.
    let first = actor + 0x588;
    let first_vtable = platform::read_u32(first) as usize;
    call1(
        platform::read_u32(first_vtable + 0x1C) as usize,
        first as u32,
    );

    let second = actor + 0x600;
    let second_vtable = platform::read_u32(second) as usize;
    call1(
        platform::read_u32(second_vtable + 0x14) as usize,
        second as u32,
    );
}

/// Destructor for the Pata-family actor.
///
/// Releases the animation holders at `+0x658`, `+0x62C`, `+0x600`, `+0x5C8`,
/// `+0x588`, `+0x548` and `+0x528`, then runs the base actor destructor
/// `0x80095130`. When `free` is positive the allocation is released with
/// `0x80162920`.
///
/// # Original
/// - Ghidra: `FUN_80ae5110` at `0x80AE5110` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae5110_FUN_80ae5110.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor to destroy; zero is accepted.
/// * `free` - greater than zero releases the allocation.
///
/// # Returns
/// `actor`, unchanged.
///
/// # Side effects
/// Destroys sub-objects and may free heap memory.
///
/// # Safety
/// `actor` must be a constructed Pata-family object or zero.
///
/// # Confidence
/// high - the teardown order and all seven holders are explicit.
pub unsafe fn fn_80ae5110(actor: usize, free: i32) -> usize {
    if actor != 0 {
        call2(0x8016_5E70, (actor + 0x658) as u32, 0xFFFF_FFFF);
        call2(0x8016_5E70, (actor + 0x62C) as u32, 0xFFFF_FFFF);
        call2(0x8016_76A0, (actor + 0x600) as u32, 0xFFFF_FFFF);
        // observed: the original re-tests `actor + 0x5C8`, which is never 0.
        if actor + 0x5C8 != 0 {
            call2(0x8016_8D80, (actor + 0x5C8) as u32, 0);
        }
        call2(0x8016_9D20, (actor + 0x588) as u32, 0xFFFF_FFFF);
        call2(0x8016_9D20, (actor + 0x548) as u32, 0xFFFF_FFFF);
        call2(0x8006_9060, (actor + 0x528) as u32, 0xFFFF_FFFF);
        call2(0x8009_5130, actor as u32, 0);

        if free > 0 {
            call1(0x8016_2920, actor as u32);
        }
    }
    actor
}

/// Deleting destructor of the `pukupuku` block: releases the sub-objects and
/// optionally frees the actor.
///
/// `0x8015F800(actor, 0)` is always called for a non-null actor (it walks the
/// four embedded holders); the free call `0x802B9280` only runs when the
/// second argument is positive, which is the usual `delete this` flag.
///
/// # Original
/// - Ghidra: `FUN_80ae5800` at `0x80AE5800` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae5800_FUN_80ae5800.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `this` pointer; may be null.
/// - `free`: non-zero to release the memory after the sub-objects.
///
/// # Returns
/// The `actor` pointer, as the C++ ABI expects from a deleting destructor.
///
/// # Side effects
/// Releases sub-objects and may return the block to the allocator.
///
/// # Safety
/// `actor` must be null or the live object built by [`fn_80ae5980`].
///
/// # Confidence
/// high - both calls, the null guard and the return are literal.
pub unsafe fn fn_80ae5800(actor: usize, free: i32) -> usize {
    if actor != 0 {
        call2(0x8015_F800, actor as u32, 0);
        if free > 0 {
            call1(0x802B_9280, actor as u32);
        }
    }
    actor
}

/// 48-byte deleting-destructor forwarder: `0x802DCBFC(free, free, this)`.
///
/// # Original
/// - Ghidra: `FUN_80ae5920` at `0x80AE5920` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae5920_FUN_80ae5920.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `this` pointer.
/// - `free`: the ABI flag word, duplicated in both argument slots by the
///   original compiler output.
///
/// # Side effects
/// Delegates teardown to `0x802DCBFC`.
///
/// # Safety
/// `actor` must be a live object of this class.
///
/// # Confidence
/// high - the three-argument forward is the whole function.
pub unsafe fn fn_80ae5920(actor: usize, free: u32) {
    crate::game::bases::interface_call_thunk::<u32>(actor as usize, free, 0x18);
}

/// Second 48-byte deleting-destructor forwarder, identical to
/// [`fn_80ae5920`].
///
/// # Original
/// - Ghidra: `FUN_80ae5950` at `0x80AE5950` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae5950_FUN_80ae5950.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `this` pointer.
/// - `free`: the ABI flag word.
///
/// # Side effects
/// Delegates teardown to `0x802DCBFC`.
///
/// # Safety
/// `actor` must be a live object of this class.
///
/// # Confidence
/// high - byte-for-byte the same call as `0x80AE5920`.
pub unsafe fn fn_80ae5950(actor: usize, free: u32) {
    crate::game::bases::interface_call_thunk::<u32>(actor as usize, free, 0x24);
}

/// Allocating constructor of the `0x6C8`-byte `daEnPata_c` actor.
///
/// Allocates `0x6C8` bytes, runs the base constructor, installs class vtable
/// `0x80B60468`, then builds the model holder at `+0x528`, the matrix at
/// `+0x548`, the second matrix at `+0x588`, the animation holder at `+0x5C8`
/// (vtable `0x80B330E0`) and three `0x38`-byte embedded sub-objects at
/// `+0x600`, `+0x62C` and `+0x658`. Each of those three is a two-step build:
/// the `0x803295D8` stub vtable, then `0x8016A5E0`, then the final vtable
/// (`0x80329578` for the first, `0x80329518` for the other two). The linker
/// tail word `+0x680` is cleared last.
///
/// # Original
/// - Ghidra: `FUN_80ae3540` at `0x80AE3540` (264 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae3540_FUN_80ae3540.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates memory and writes the whole construction skeleton.
///
/// # Safety
/// Must run with the REL image mapped at the synthetic base.
///
/// # Confidence
/// high - every store and call is literal; only the implicit receiver of the
/// base constructor had to be restored (Ghidra prints no argument).
pub unsafe fn fn_80ae3540() -> usize {
    let actor = call1(FN_801628C0, 0x6C8) as usize;
    if actor == 0 {
        return 0;
    }

    // inferred: the export prints no argument, but the fresh block is live in r3.
    call1(FN_80094E80, actor as u32);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x80B6_0468)); // class vtable
    call1(FN_80069020, (actor + 0x528) as u32); // model holder
    platform::write_u32(actor + 0x544, 0);
    call1(FN_80169CD0, (actor + 0x548) as u32); // matrix
    call1(FN_80169CD0, (actor + 0x588) as u32); // second matrix
    call1(FN_80168D10, (actor + 0x5C8) as u32); // animation holder
    platform::write_u32(actor + 0x5C8, crate::platform::rel(0x80B3_30E0));
    platform::write_u32(actor + 0x600, 0x8032_95D8);
    platform::write_u32(actor + 0x604, 0);
    platform::write_u32(actor + 0x608, 0);
    call1(FN_8016A5E0, (actor + 0x60C) as u32);
    platform::write_u32(actor + 0x600, 0x8032_9578);
    platform::write_u32(actor + 0x628, 0);
    platform::write_u32(actor + 0x62C, 0x8032_95D8);
    platform::write_u32(actor + 0x630, 0);
    platform::write_u32(actor + 0x634, 0);
    call1(FN_8016A5E0, (actor + 0x638) as u32);
    platform::write_u32(actor + 0x62C, 0x8032_9518);
    platform::write_u32(actor + 0x654, 0);
    platform::write_u32(actor + 0x658, 0x8032_95D8);
    platform::write_u32(actor + 0x65C, 0);
    platform::write_u32(actor + 0x660, 0);
    call1(FN_8016A5E0, (actor + 0x664) as u32);
    platform::write_u32(actor + 0x658, 0x8032_9518);
    platform::write_u32(actor + 0x680, 0);
    actor
}

/// Releases the two matrices of `daEnPata_c` through their virtual slot
/// `+0x14`.
///
/// # Original
/// - Ghidra: `FUN_80ae3860` at `0x80AE3860` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae3860_FUN_80ae3860.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose `+0x548` and `+0x588` matrices are live.
///
/// # Returns
/// `1` unconditionally (the export's constant result).
///
/// # Side effects
/// Two virtual calls; the callees are not named by the export.
///
/// # Safety
/// Both holder vtables and their slot `+0x14` must be callable.
///
/// # Confidence
/// high - both double dereferences and the constant `1` are literal.
pub unsafe fn fn_80ae3860(actor: usize) -> u32 {
    let first = crate::game::layouts::DaEnPolter::at(actor as usize).unk_548() as usize;
    call1(platform::read_u32(first + 0x14) as usize, (actor + 0x548) as u32);
    let second = crate::game::layouts::DaEnPolter::at(actor as usize).unk_588() as usize;
    call1(platform::read_u32(second + 0x14) as usize, (actor + 0x588) as u32);
    1
}

/// Places the two Pata matrices from the actor position and rotation.
///
/// The first holder at `+0x548` receives the world position `+0xAC..+0xB4` and
/// the three rotation halfwords `+0x100`/`+0x102`/`+0x104` (pitch, yaw, roll in
/// the order the export applies them); the second at `+0x588` receives the
/// same position with `32.0` (`0x80B30E78`) subtracted from z and a zero
/// rotation. Both are committed with the model transform, the scale vector at
/// `+0xDC` and a cleared "dirty" flag.
///
/// # Original
/// - Ghidra: `FUN_80ae38d0` at `0x80AE38D0` (404 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae38d0_FUN_80ae38d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with an initialised `+0x548`/`+0x588` pair.
///
/// # Side effects
/// Builds two 3x4 matrices and commits them to the two holders.
///
/// # Safety
/// The matrix scratch at `+0x7C` and both holders must be valid.
///
/// # Confidence
/// medium - every call and store is literal; the rotation-setter roles come
/// from the identical sequence in [`fn_80b00460`], and the `+0xDC` vector is
/// taken as the scale by its position in that sequence.
pub unsafe fn fn_80ae38d0(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        read_f32(actor + 0xAC),
        read_f32(actor + 0xB0),
        read_f32(actor + 0xB4),
    ]);
    let mut rotation = crate::platform::GuestLocal::new( [
        platform::read_u16(actor + 0x100),
        platform::read_u16(actor + 0x102),
        platform::read_u16(actor + 0x104),
    ]);
    // observed: world position + rotation -> matrix, as in fn_80b00460.
    call3(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        1,
    );
    call4_f64x3(
        0x801C_0BD0,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        (actor + 0x7C) as u32,
    );

    let mut angle = crate::platform::GuestLocal::new( [rotation[0], 0u16]);
    call2(0x8016_ECB0, (actor + 0x7C) as u32, angle.as_mut_ptr() as u32);
    angle[0] = rotation[1];
    call2(0x8016_EDD0, (actor + 0x7C) as u32, angle.as_mut_ptr() as u32);
    angle[0] = rotation[2];
    call2(0x8016_EEF0, (actor + 0x7C) as u32, angle.as_mut_ptr() as u32);

    call2(FN_8016A170, (actor + 0x548) as u32, (actor + 0x7C) as u32);
    call2(FN_8016A150, (actor + 0x548) as u32, (actor + 0xDC) as u32);
    call2(FN_8016A1A0, (actor + 0x548) as u32, 0);

    // Second holder: the same matrix 32.0 units below, with no rotation.
    let mut position2 = crate::platform::GuestLocal::new( [
        read_f32(actor + 0xAC),
        read_f32(actor + 0xB0),
        read_f32(actor + 0xB4) - read_f32(crate::platform::rel(0x80B3_0E78)), // 32.0
    ]);
    let mut rotation2 = crate::platform::GuestLocal::new( [0u16; 3]);
    call3(
        0x8006_4AF0,
        position2.as_mut_ptr() as u32,
        rotation2.as_mut_ptr() as u32,
        1,
    );
    call4_f64x3(
        0x801C_0BD0,
        position2[0] as f64,
        position2[1] as f64,
        position2[2] as f64,
        (actor + 0x7C) as u32,
    );
    call2(0x8016_ECB0, (actor + 0x7C) as u32, rotation2.as_mut_ptr() as u32);
    call2(0x8016_EDD0, (actor + 0x7C) as u32, rotation2.as_mut_ptr() as u32);
    call2(0x8016_EEF0, (actor + 0x7C) as u32, rotation2.as_mut_ptr() as u32);
    call2(FN_8016A170, (actor + 0x588) as u32, (actor + 0x7C) as u32);
    call2(FN_8016A150, (actor + 0x588) as u32, (actor + 0xDC) as u32);
    call2(FN_8016A1A0, (actor + 0x588) as u32, 0);
}

// ---------------------------------------------------------------------------
// 85b. `daEnPata_c` poltergeist binder and the contact/anchor tests
// ---------------------------------------------------------------------------

/// Builds the `poltergeist` model, its three animation holders and the
/// `pol_light` sub-model of `daEnPata_c`.
///
/// The model is loaded from `g3d/poltergeist.brres` under the name
/// `poltergeist` (`0x80B60428` / `0x80B60440`). The variant word at `+0x6B0`
/// indexes four pointer arrays: `0x80B603E0` (`pol_block_hatena`),
/// `0x80B603E8` (its damage clip), `0x80B60418` (`pol_light_hatena`) and
/// `0x80B60420` (`pol_light_shokudai`). The chain is: block model into
/// `+0x548` (animation id `0x128`), block damage clip into `+0x62C`,
/// `pol_light` into `+0x588` (id `0x32C`), the light animation into `+0x5C8`,
/// the second light animation into `+0x600`, and `pol_light_st`
/// (`0x80B60458`) into `+0x658`, which is then enabled through the light
/// holder's virtual slot `+0x18`.
///
/// # Original
/// - Ghidra: `FUN_80ae3c60` at `0x80AE3C60` (624 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae3c60_FUN_80ae3c60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPata_c` instance; `+0x6B0` selects the variant.
///
/// # Side effects
/// Loads a BRRES file, allocates animation objects and writes the seven
/// holder/sub-object fields.
///
/// # Safety
/// The stage pointer at `0x8042A038`, the resource tables and the holders must
/// all be valid; the export recovers `actor` from the `0x802DCD74` save
/// fragment, so it is passed explicitly here.
///
/// # Confidence
/// medium - every call, index and constant is literal; the holder roles come
/// from the shared binder idiom used by [`fn_80ae3540`]'s neighbours.
pub unsafe fn fn_80ae3c60(actor: usize) {
    // observed: 0x802DCD74 is the section prologue; the actor is live in r3.
    call5(
        FN_800690C0,
        (actor + 0x528) as u32,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    let model = call3(
        FN_800DF180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x80B6_0440), // "poltergeist"
        crate::platform::rel(0x80B6_0428), // "g3d/poltergeist.brres"
    );
    platform::write_u32(actor + 0x544, model);

    let variant = platform::read_u32(actor + 0x6B0) as usize;
    let block = crate::platform::GuestLocal::new( call2(
        FN_80239E30,
        (actor + 0x544) as u32,
        platform::read_u32(crate::platform::rel(0x80B6_03E0) + variant * 4),
    ));
    call6(
        FN_80169D90,
        (actor + 0x548) as u32,
        (block.as_ptr() as *const u32) as u32,
        (actor + 0x528) as u32,
        0x128,
        1,
        0,
    );
    call1(FN_80064BF0, (actor + 0x548) as u32);

    let block_damage = call2(
        FN_8023A190,
        (actor + 0x544) as u32,
        platform::read_u32(crate::platform::rel(0x80B6_03E8) + variant * 4),
    );
    let block_pair = crate::platform::GuestLocal::new( [*block, block_damage]);
    call6(
        FN_80165C30,
        (actor + 0x62C) as u32,
        (block_pair.as_ptr().add(0) as *const u32) as u32,
        (block_pair.as_ptr().add(1) as *const u32) as u32,
        (actor + 0x528) as u32,
        0,
        1,
    );

    let light = crate::platform::GuestLocal::new( call2(FN_80239E30, (actor + 0x544) as u32, crate::platform::rel(0x80B6_044C))); // "pol_light"
    call6(
        FN_80169D90,
        (actor + 0x588) as u32,
        (light.as_ptr() as *const u32) as u32,
        (actor + 0x528) as u32,
        0x32C,
        1,
        0,
    );
    call1(FN_80064BF0, (actor + 0x588) as u32);

    let light_anim = call2(
        FN_8023A0B0,
        (actor + 0x544) as u32,
        platform::read_u32(crate::platform::rel(0x80B6_0418) + variant * 4),
    );
    // observed 0x80AE3D48 `mr r27,r3` (the 0x80239E30 "pol_light" result) and
    // 0x80AE3D98 `stw r27,0x1c(r1)`: the pair starts from the light model.
    let light_pair = crate::platform::GuestLocal::new( [*light, light_anim]);
    call5(
        FN_801650D0,
        (actor + 0x5C8) as u32,
        (light_pair.as_ptr().add(0) as *const u32) as u32,
        (light_pair.as_ptr().add(1) as *const u32) as u32,
        (actor + 0x528) as u32,
        0,
    );
    let light_attach = crate::platform::GuestLocal::new( [light_anim, 0u32]);
    call4(
        FN_801651F0,
        (actor + 0x5C8) as u32,
        (actor + 0x588) as u32,
        light_attach.as_ptr() as u32,
        0,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(0x80B3_0E70)) as f64, // 1.0
        (actor + 0x588) as u32,
        (actor + 0x5C8) as u32,
    );

    let light2 = call2(
        FN_8023A270,
        (actor + 0x544) as u32,
        platform::read_u32(crate::platform::rel(0x80B6_0420) + variant * 4),
    );
    // observed 0x80AE3E00 `stw r27,0x14(r1)`.
    let light2_pair = crate::platform::GuestLocal::new( [*light, light2]);
    call6(
        FN_80167420,
        (actor + 0x600) as u32,
        (light2_pair.as_ptr().add(0) as *const u32) as u32,
        (light2_pair.as_ptr().add(1) as *const u32) as u32,
        (actor + 0x528) as u32,
        0,
        1,
    );
    let light2_attach = crate::platform::GuestLocal::new( [light2, 0u32]);
    call5(
        FN_80167800,
        (actor + 0x600) as u32,
        (actor + 0x588) as u32,
        light2_attach.as_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(0x80B3_0E70)) as f64, // 1.0
        (actor + 0x588) as u32,
        (actor + 0x600) as u32,
    );

    let light_st = call2(FN_8023A190, (actor + 0x544) as u32, crate::platform::rel(0x80B6_0458)); // "pol_light_st"
    // observed 0x80AE3E60 `stw r27,0xc(r1)`.
    let st_pair = crate::platform::GuestLocal::new( [*light, light_st]);
    call6(
        FN_80165C30,
        (actor + 0x658) as u32,
        (st_pair.as_ptr().add(0) as *const u32) as u32,
        (st_pair.as_ptr().add(1) as *const u32) as u32,
        (actor + 0x528) as u32,
        0,
        1,
    );

    let light_vtable = platform::read_u32(actor + 0x588) as usize;
    call2(
        platform::read_u32(light_vtable + 0x18) as usize,
        (actor + 0x588) as u32,
        (actor + 0x658) as u32,
    );
    call3(FN_80166340, (actor + 0x658) as u32, 1, 0);
    call3_f64(
        FN_801662F0,
        read_f32(crate::platform::rel(0x80B3_0E84)) as f64, // 0.0
        (actor + 0x658) as u32,
        0,
    );
    call1(FN_800690E0, (actor + 0x528) as u32);
}

/// Contact test of `daEnPata_c`: the four live players against either the
/// actor's own 128-unit box or the box of a looked-up object.
///
/// The byte at `+0x6B4` selects a map object through `0x8008E890`; when that
/// lookup succeeds its `(x, y, width, height)` rectangle is used, otherwise the
/// test falls back to the actor's own position with a `128.0` extent
/// (`0x80B30E8C`). Only players on the same layer byte (`+0x38F`) count.
///
/// # Original
/// - Ghidra: `FUN_80ae3ed0` at `0x80AE3ED0` (432 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae3ed0_FUN_80ae3ed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPata_c` instance.
///
/// # Returns
/// `1` when a matching live player lies inside the box, else `0`.
///
/// # Side effects
/// None; every call is a read-only query. The `unaff_GQR0` merge block of the
/// export only loads two quantised floats that the body never reads, so it is
/// omitted.
///
/// # Safety
/// The player table `0x80429CA8`/`0x80429E98` and the stage at `0x8042A1C8`
/// must be initialised.
///
/// # Confidence
/// medium - the rectangle elements and the fallback box are literal; the
/// `+0x6B4` object id and the rect order are inferred from `0x8008E890`'s
/// documented four-float output.
pub unsafe fn fn_80ae3ed0(actor: usize) -> u32 {
    let mut object_id = platform::read_u32(actor + 0x6B4) & 0xFF;
    let mut rect = crate::platform::GuestLocal::new( [0f32; 4]);
    if object_id != 0 {
        let slot = platform::read_u8(platform::read_u32(0x8042_A1C8) as usize + 0x120E) as usize;
        let mut owner = platform::read_u32(0x8042_9E98) as usize + slot * 0x3B0;
        if platform::read_u32(owner + 0x2C) == 0 {
            owner = 0;
        }
        let found = call3(
            0x8008_E890,
            owner as u32,
            object_id,
            rect.as_mut_ptr() as u32,
        );
        if found == 0 {
            object_id = 0;
        }
    }

    let extent = read_f32(crate::platform::rel(0x80B3_0E8C)); // 128.0
    let mut slot = 0usize;
    let mut bit = 1u32;
    loop {
        if (bit & platform::read_u8(0x8042_9CA8) as u32) != 0 {
            let player = call1(0x8005_F900, slot as u32) as usize;
            if player != 0
                && platform::read_u8(player + 0x38F) == platform::read_u8(actor + 0x38F)
            {
                let x = read_f32(player + 0xAC);
                let y = read_f32(player + 0xB0);
                let inside = if object_id == 0 {
                    y <= read_f32(actor + 0xB0)
                        && read_f32(actor + 0xB0) - extent <= y
                        && (x - read_f32(actor + 0xAC)).abs() <= extent
                } else {
                    rect[0] <= x
                        && x <= rect[0] + rect[2]
                        && y <= rect[1]
                        && rect[1] - rect[3] <= y
                };
                if inside {
                    return 1;
                }
            }
        }
        slot += 1;
        bit <<= 1;
        if slot > 3 {
            return 0;
        }
    }
}

/// Fixed 48-unit player box test of `daEnPata_c`.
///
/// For every live player on the same layer, the player's own contact offsets
/// `+0xD0`/`+0xD4` are added to its position and the result is tested against
/// the actor's `48.0` x `48.0` box (`0x80B30DE4` / `0x80B30DE8`).
///
/// # Original
/// - Ghidra: `FUN_80ae4080` at `0x80AE4080` (320 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae4080_FUN_80ae4080.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPata_c` instance.
///
/// # Returns
/// `1` when a player's offset position lies inside the box, else `0`.
///
/// # Side effects
/// None. The export has no null check between the player-mask bit and the
/// dereference, so the live-bit invariant is preserved here.
///
/// # Safety
/// Every bit set in `0x80429CA8` must correspond to a live player object.
///
/// # Confidence
/// medium - the four comparisons and both constants are literal; the
/// `+0xD0`/`+0xD4` pair is inferred to be the player's contact half-extent.
pub unsafe fn fn_80ae4080(actor: usize) -> u32 {
    let half_x = read_f32(crate::platform::rel(0x80B3_0DE4)); // 48.0
    let half_y = read_f32(crate::platform::rel(0x80B3_0DE8)); // 48.0
    let mut slot = 0usize;
    let mut bit = 1u32;
    loop {
        if (bit & platform::read_u8(0x8042_9CA8) as u32) != 0 {
            let player = call1(0x8005_F900, slot as u32) as usize;
            if platform::read_u8(player + 0x38F) == crate::game::layouts::DActor::at(actor as usize).layer() {
                let x = read_f32(player + 0xAC) + read_f32(player + 0xD0);
                let y = read_f32(player + 0xB0) + read_f32(player + 0xD4);
                if crate::game::layouts::DBaseActor::at(actor as usize).pos().x() - half_x <= x
                    && x <= crate::game::layouts::DBaseActor::at(actor as usize).pos().x() + half_x
                    && y <= crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + half_y
                    && crate::game::layouts::DBaseActor::at(actor as usize).pos().y() - half_y <= y
                {
                    return 1;
                }
            }
        }
        slot += 1;
        bit <<= 1;
        if slot > 3 {
            return 0;
        }
    }
}
