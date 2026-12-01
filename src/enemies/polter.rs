//! `daEnPolter_c`: 10 functions.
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

    platform::write_u32(actor + 0x684, crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits());
    platform::write_u32(actor + 0x688, crate::game::layouts::DBaseActor::at(actor as usize).pos().y().to_bits());
    platform::write_u32(actor + 0x68C, crate::game::layouts::DBaseActor::at(actor as usize).pos().z().to_bits());

    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(gravity);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B3_0E7C))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(gravity);

    let offset_x = x - read_f32(reference + 0x38);
    write_f32(actor + 0x684, offset_x);
    write_f32(actor + 0x688, read_f32(reference + 0x3C) - crate::game::layouts::DBaseActor::at(actor as usize).pos().y());

    let scale = read_f32(reference + 0x40);
    platform::write_u8(actor + 0x6BE, 0);
    if offset_x <= read_f32(crate::platform::rel(0x80B3_0E90)) * scale {
        platform::write_u8(actor + 0x6BE, 1);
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

    write_f32(actor + 0x688, read_f32(actor + 0x688) - crate::game::layouts::DBaseActor::at(actor as usize).speed().y());

    let limit;
    if platform::read_u32(actor + 0x6B0) == 0 {
        let yaw = (crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16) as i16;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((yaw.wrapping_add(0x400) as u16) as i16);
        limit = read_f32(crate::platform::rel(0x80B3_0E74));
        let pitch = (crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16) as i16;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((pitch.wrapping_add(0x80) as u16) as i16);
    } else if platform::read_u8(actor + 0x6BE) == 0 {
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

    if read_f32(actor + 0x688) <= limit {
        write_f32(actor + 0x688, limit);
        let class_vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(class_vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(0x80B7_70D0),
        );
    }

    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(read_f32(reference + 0x3C) - read_f32(actor + 0x688));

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
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(read_f32(reference + 0x3C) - read_f32(actor + 0x688));

    if platform::read_u16(actor + 0x500) == 0 {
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

    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(read_f32(reference + 0x3C) - read_f32(actor + 0x688));

    if platform::read_u8(actor + 0x6BE) == 0 {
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

    if platform::read_u16(actor + 0x500) == 0 {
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

    let mut relative = crate::platform::GuestLocal::new( [0f32; 2]);
    relative[0] = contact_x - crate::game::layouts::DBaseActor::at(actor as usize).pos().x();
    relative[1] = contact_z - crate::game::layouts::DBaseActor::at(actor as usize).pos().y();

    write_f32(actor + 0x690, contact_x);
    write_f32(actor + 0x694, contact_z);
    platform::write_u32(actor + 0x698, crate::game::layouts::DBaseActor::at(actor as usize).pos().z().to_bits());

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
    platform::write_u32(actor + 0x6AC, 0);
    platform::write_u16(actor + 0x502, 10);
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

    if platform::read_u32(actor + 0x6B0) == 0 {
        let yaw = (crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16) as i16;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((yaw.wrapping_add(0x1800) as u16) as i16);
        let pitch = (crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16) as i16;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((pitch.wrapping_add(0x1000) as u16) as i16);
    } else if platform::read_u8(actor + 0x6BE) == 0 {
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

    if platform::read_u16(actor + 0x502) == 0 {
        fn_80ae41c0(actor);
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
    if fn_80ae4080(actor) != 0 {
        call2(switch_state, actor as u32, crate::platform::rel(0x80B7_7050));
        return;
    }
    if fn_80ae3ed0(actor) != 0 {
        if platform::read_u16(actor + 0x6C0) == 0 {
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
    let hit = fn_80ae4080(actor) != 0 || platform::read_u16(actor + 0x500) == 0;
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
    let target = call1(FN_80064740, this as u32) as usize;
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
        let _ = fn_80ae4410(this, d.as_mut_ptr() as usize, 0x200);
        fn_80ae4380(this);
    }

    if crate::game::layouts::DEn::at(this as usize).timer_0() == 0 {
        let msg = if mode == 0 {
            crate::platform::rel(W142_MSG_80B77110)
        } else {
            crate::platform::rel(W142_MSG_80B77150)
        };
        w141_vcall((this + 0x60) as u32, 0xD4, msg);
    }
    let _ = w141_vcall0((this + 0x658) as u32, 0x14);
}
